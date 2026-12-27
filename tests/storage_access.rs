use arraydeque::ArrayDeque;

#[test]
fn raw_storage_access_preserves_wrapped_live_values() {
    let mut deque: ArrayDeque<String, 4> = ArrayDeque::new();
    deque.extend_back([String::from("front"), String::from("back")]);
    deque.push_front(String::from("wrapped")).unwrap();

    // SAFETY: slots 3, 0 and 1 contain initialized Strings; each remains valid.
    // Slot 2 is spare capacity and its value never becomes part of the deque.
    unsafe {
        let storage = deque.as_uninit_slice_mut();
        storage[3].assume_init_mut().push_str("-changed");
        storage[0].assume_init_mut().push_str("-changed");
        storage[2].write(String::from("spare"));
        storage[2].assume_init_drop();
    }

    assert_eq!(deque.pop_front().as_deref(), Some("wrapped-changed"));
    assert_eq!(deque.pop_front().as_deref(), Some("front-changed"));
    assert_eq!(deque.pop_front().as_deref(), Some("back"));
}

#[test]
fn safe_mutable_slices_preserve_wrapped_live_values() {
    let mut deque: ArrayDeque<String, 4> = ArrayDeque::new();
    deque.extend_back([String::from("front"), String::from("back")]);
    deque.push_front(String::from("wrapped")).unwrap();
    let (first, second) = deque.as_mut_slices();
    for value in first.iter_mut().chain(second) {
        value.push_str("-changed");
    }
    assert_eq!(deque.pop_front().as_deref(), Some("wrapped-changed"));
    assert_eq!(deque.pop_front().as_deref(), Some("front-changed"));
    assert_eq!(deque.pop_front().as_deref(), Some("back-changed"));
}
