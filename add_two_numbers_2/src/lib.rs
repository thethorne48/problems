// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

struct Solution;

impl Solution {
    fn append_node(
        list_node: &mut Option<Box<ListNode>>,
        val: Box<ListNode>,
    ) -> &mut Option<Box<ListNode>> {
        if list_node.is_some() {
            let node = list_node.as_mut().unwrap();
            node.next = Some(val);
            &mut node.next
        } else {
            let _ = list_node.insert(val);
            list_node
        }
    }

    /// Take the node sum and ensure it fits in the ListNode constraints (0 >= val <= 9).
    /// Any incoming value will be at most 19 (9 + 9 + 1).
    fn handle_remainder(mut sum: i32) -> (i32, i32) {
        let rem;
        if sum > 9 {
            rem = 1;
            sum -= 10;
        } else {
            rem = 0;
        }
        (sum, rem)
    }

    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (mut a, mut b) = (l1, l2);
        let mut rem = 0;
        let mut res = None;
        let mut cur = &mut res;
        loop {
            (a, b, cur) = match (a, b) {
                (Some(l1), Some(l2)) => {
                    let (sum, r) = Self::handle_remainder(l1.val + l2.val + rem);
                    rem = r;

                    (
                        l1.next,
                        l2.next,
                        Self::append_node(cur, Box::new(ListNode::new(sum))),
                    )
                }
                (Some(mut l1), None) => {
                    let (sum, r) = Self::handle_remainder(l1.val + rem);
                    rem = r;
                    l1.val = sum;

                    (l1.next.clone(), None, Self::append_node(cur, l1))
                }
                (None, Some(mut l2)) => {
                    let (sum, r) = Self::handle_remainder(l2.val + rem);
                    rem = r;
                    l2.val = sum;

                    (None, l2.next.clone(), Self::append_node(cur, l2))
                }
                (None, None) => break,
            };
        }
        if rem != 0 {
            Self::append_node(cur, Box::new(ListNode::new(rem)));
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use crate::{ListNode, Solution};

    #[test]
    fn example_1() {
        let (mut l1_a, mut l1_b, l1_c) = (ListNode::new(2), ListNode::new(4), ListNode::new(3));
        l1_b.next = Some(Box::new(l1_c));
        l1_a.next = Some(Box::new(l1_b));

        let (mut l2_a, mut l2_b, l2_c) = (ListNode::new(5), ListNode::new(6), ListNode::new(4));
        l2_b.next = Some(Box::new(l2_c));
        l2_a.next = Some(Box::new(l2_b));
        let result = Solution::add_two_numbers(Some(Box::new(l1_a)), Some(Box::new(l2_a)));
        let (mut expected_a, mut expected_b, expected_c) =
            (ListNode::new(7), ListNode::new(0), ListNode::new(8));
        expected_b.next = Some(Box::new(expected_c));
        expected_a.next = Some(Box::new(expected_b));
        assert_eq!(result, Some(Box::new(expected_a)));
    }

    #[test]
    fn example_2() {
        let l1 = ListNode::new(0);

        let l2 = ListNode::new(0);
        let result = Solution::add_two_numbers(Some(Box::new(l1)), Some(Box::new(l2)));
        let expected = ListNode::new(0);
        assert_eq!(result, Some(Box::new(expected)));
    }

    #[test]
    fn example_3() {
        let (mut l1_a, mut l1_b, mut l1_c, mut l1_d, mut l1_e, mut l1_f, l1_g) = (
            ListNode::new(9),
            ListNode::new(9),
            ListNode::new(9),
            ListNode::new(9),
            ListNode::new(9),
            ListNode::new(9),
            ListNode::new(9),
        );
        l1_f.next = Some(Box::new(l1_g));
        l1_e.next = Some(Box::new(l1_f));
        l1_d.next = Some(Box::new(l1_e));
        l1_c.next = Some(Box::new(l1_d));
        l1_b.next = Some(Box::new(l1_c));
        l1_a.next = Some(Box::new(l1_b));

        let (mut l2_a, mut l2_b, mut l2_c, l2_d) = (
            ListNode::new(9),
            ListNode::new(9),
            ListNode::new(9),
            ListNode::new(9),
        );
        l2_c.next = Some(Box::new(l2_d));
        l2_b.next = Some(Box::new(l2_c));
        l2_a.next = Some(Box::new(l2_b));

        let result = Solution::add_two_numbers(Some(Box::new(l1_a)), Some(Box::new(l2_a)));
        let (
            mut expected_a,
            mut expected_b,
            mut expected_c,
            mut expected_d,
            mut expected_e,
            mut expected_f,
            mut expected_g,
            expected_h,
        ) = (
            ListNode::new(8),
            ListNode::new(9),
            ListNode::new(9),
            ListNode::new(9),
            ListNode::new(0),
            ListNode::new(0),
            ListNode::new(0),
            ListNode::new(1),
        );
        expected_g.next = Some(Box::new(expected_h));
        expected_f.next = Some(Box::new(expected_g));
        expected_e.next = Some(Box::new(expected_f));
        expected_d.next = Some(Box::new(expected_e));
        expected_c.next = Some(Box::new(expected_d));
        expected_b.next = Some(Box::new(expected_c));
        expected_a.next = Some(Box::new(expected_b));
        assert_eq!(result, Some(Box::new(expected_a)));
    }
}
