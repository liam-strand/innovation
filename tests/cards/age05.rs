use crate::check;

#[test]
fn b048_statistics() {
    // p1 picks the value; p2 has to take back all of those cards.
    check(
        "5.p1 p1 [Y:B048,B004] p2 [] hand(B009) score(B001,B002,B016)",
        "5.p1 x B048 1:!p2{p1{c 1}; > B002,B001 hand} 2:p1{kY>}",
        "5.p1/1 p1 [Y>:B048,B004] p2 [] hand(B001,B002,B009) score(B016)",
    );
}
