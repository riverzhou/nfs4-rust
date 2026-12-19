//! Ninetieth small batch: intrusive list push-front and push-back (lock omitted).

/// `sub_56DF30`: push node at head; node.next=old head; count++, head=node;
/// if old list empty tail=node; dirty|=1. node==0 no-op.
pub fn sub_56df30(
    node: u32,
    head: &mut u32,
    tail: &mut u32,
    count: &mut u32,
    dirty: &mut u8,
    next: &mut [u32],
) {
    if node != 0 {
        next[node as usize] = *head;
        *count += 1;
        *head = node;
        if next[node as usize] == 0 {
            *tail = node;
        }
        *dirty |= 1;
    }
}
/// `sub_56DF70`: append node at tail; node.next=0; count++, tail=node;
/// if old tail null head=node else oldtail.next=node; dirty|=1. node==0 no-op.
pub fn sub_56df70(
    node: u32,
    head: &mut u32,
    tail: &mut u32,
    count: &mut u32,
    dirty: &mut u8,
    next: &mut [u32],
) {
    let v4 = *tail;
    if node != 0 {
        next[node as usize] = 0;
        *count += 1;
        *tail = node;
        if v4 == 0 {
            *head = node;
            *dirty |= 1;
        } else {
            next[v4 as usize] = node;
            *dirty |= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intrusive_list_push_front_and_back_match_decompile() {
        let mut next = [0u32; 8];
        let (mut head, mut tail, mut count, mut dirty) = (0u32, 0u32, 0u32, 0u8);
        sub_56df30(1, &mut head, &mut tail, &mut count, &mut dirty, &mut next);
        assert_eq!((head, tail, count, dirty, next[1]), (1, 1, 1, 1, 0));
        sub_56df30(2, &mut head, &mut tail, &mut count, &mut dirty, &mut next);
        assert_eq!((head, tail, count, next[2], next[1]), (2, 1, 2, 1, 0));
        sub_56df70(3, &mut head, &mut tail, &mut count, &mut dirty, &mut next);
        assert_eq!((head, tail, count, next[1], next[3]), (2, 3, 3, 3, 0));
        sub_56df70(4, &mut head, &mut tail, &mut count, &mut dirty, &mut next);
        assert_eq!((head, tail, count, next[3], next[4]), (2, 4, 4, 4, 0));
        let before = (head, tail, count, dirty);
        sub_56df30(0, &mut head, &mut tail, &mut count, &mut dirty, &mut next);
        sub_56df70(0, &mut head, &mut tail, &mut count, &mut dirty, &mut next);
        assert_eq!((head, tail, count, dirty), before);
    }
}
