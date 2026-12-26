use super::*;

// assert!(expr), assert_eq!(left, right), or assert_ne!(left, right)

#[test]
fn test_add() {
    assert_eq!(add(2, 3), 5);
}

#[test]
#[should_panic(expected = "out of bounds")]
fn test_panic() {
    panic!("Index out of bounds");
}