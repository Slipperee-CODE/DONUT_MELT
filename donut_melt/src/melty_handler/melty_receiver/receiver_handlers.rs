use crate::melty_handler::melty_drive::DriveHandler;

use super::super::{MeltyHandler, Animatable, AccelHandler, LedHandler, ReceiverHandler, Motor};

use super::Receiver;
use super::{Channel, TelemetryPacket, SwitchState, Mode, Direction, Controller};

use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct MeltyReceiverHandler<R> {
    receiver: R,
    smoothing_funcs: [fn(f32) -> f32; 4],
}

impl<R: Receiver> MeltyReceiverHandler<R> {
    pub const fn new(receiver: R) -> Self { 
        Self { 
            receiver,
            smoothing_funcs: [Self::linear, Self::linear, Self::linear, Self::linear],
        }
    }

    fn linear(input: f32) -> f32 {
        input
    }
}

impl<R: Receiver> ReceiverHandler for MeltyReceiverHandler<R> {
    const EPSILON: u32 = 100;

    fn setup(&self) {
        // do any necessary setup here
    }

    fn set_smoothing_func(&mut self, channel: Channel, smoothing_func: fn(f32) -> f32) {
        self.smoothing_funcs[channel as usize] = smoothing_func;
    }

    fn get_channel_as_switch(&self, channel: Channel) -> SwitchState {
        let switch_value: u32 = self.receiver.get_channel(channel);
        if Self::is_close(switch_value, SwitchState::HIGH as u32) {
            SwitchState::HIGH
        } else if Self::is_close(switch_value, SwitchState::MED as u32) {
            SwitchState::MED
        } else {
            SwitchState::LOW
        }
    }

    fn is_throttle_0(&self) -> bool {
        Self::is_close(self.receiver.get_channel(Channel::THROTTLE), 0)
    }

    fn is_kill_switch_on(&self) -> bool {
        Self::is_close(self.receiver.get_channel(Channel::KILL_SWITCH), SwitchState::HIGH as u32)
    }

    fn get_mode(&self) -> Mode {
        match self.get_channel_as_switch(Channel::MODE_SWITCH) {
            SwitchState::HIGH => Mode::MELTY,
            SwitchState::MED => Mode::FAST_TANK,
            SwitchState::LOW => Mode::TANK,
        }
    }

    fn get_direction(&self) -> Direction {
        match self.get_channel_as_switch(Channel::DIRECTION_SWITCH) {
            SwitchState::HIGH => Direction::NORMAL,
            SwitchState::MED => Direction::NORMAL,
            SwitchState::LOW => Direction::REVERSE,
        }
    }

    fn get_controls(&self) -> Controller {
        let denom: f32 = (SwitchState::HIGH as u32 - SwitchState::LOW as u32) as f32; 
        let normalize = |x: u32| -> f32 {(x - SwitchState::LOW as u32) as f32 / denom};
        let smooth = |i: usize, x: f32| -> f32 { self.smoothing_funcs[i](x) };
        Controller { 
            mode: self.get_mode(),
            direction: self.get_direction(),
            left_x: smooth(0,normalize(self.receiver.get_channel(Channel::LEFT_X))),
            left_y: smooth(1,normalize(self.receiver.get_channel(Channel::LEFT_Y))),
            right_x: smooth(2, normalize(self.receiver.get_channel(Channel::RIGHT_X))),
            right_y: smooth(3, normalize(self.receiver.get_channel(Channel::RIGHT_Y))),
        }
    }

    fn send_telemetry(&self, telemetry_packet: TelemetryPacket) {
        self.receiver.send_telemetry(telemetry_packet)
    }

}

impl<A: AccelHandler, L: LedHandler, R: ReceiverHandler, D: DriveHandler, RX: Receiver> Animatable<A, L, R, D> for MeltyReceiverHandler<RX> {
    fn gather_animations(&mut self) -> Vec<Box<dyn FnMut(&mut MeltyHandler<A, L, R, D>) -> bool>> {
        let data = || {
            let mut idx: usize = 0;
            let mut start_time = Instant::now();
            let instructions: Vec<(Duration, Controller)> = vec![
                (Duration::from_secs_f32(1.0), Controller::new(Mode::FAST_TANK, Direction::NORMAL, 1.0, 1.0, 1.0, 1.0)),
                (Duration::from_secs_f32(2.0), Controller::new(Mode::FAST_TANK, Direction::NORMAL, 0.0, 0.0, 0.0, 0.0)),
                (Duration::from_secs_f32(3.0), Controller::new(Mode::FAST_TANK, Direction::NORMAL, 0.5, 0.5, 0.5, 0.5)),
            ];  
            let unstick_macro = |melty_handler: &mut MeltyHandler<A, L, R, D>| -> bool {
                if idx >= instructions.len() {
                    return false;
                }
                if start_time.elapsed() > instructions[idx].0 {
                    idx += 1
                }
                melty_handler.melty_state.curr_controls = Some(instructions[idx].1.clone());
                return true;
            };
            return unstick_macro
        };
        
        match self.get_channel_as_switch(Channel::BUTTON_A) {
            SwitchState::HIGH => {
                vec![Box::new(data())]
            },
            _ => {
                vec![]
            }
        }
    }
}