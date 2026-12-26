use crate::check;

#[test]
fn b018_canal_building() {
    // All the highest cards of both, ties included.
    check(
        "5.p1 p1 [Y:B018] hand(B001,B026,B027) score(B016,B002) p2 []",
        "5.p1 x B018 1:p1{c 1; w B027,B026 <> B016}",
        "5.p1/1 p1 [Y:B018] hand(B001,B016) score(B002,B026,B027) p2 []",
    );
    // Even if one side is empty.
    check(
        "5.p1 p1 [Y:B018] hand(B001) p2 []",
        "5.p1 x B018 1:p1{c 1; w B001 <>}",
        "5.p1/1 p1 [Y:B018] score(B001) p2 []",
    );
    check(
        "5.p1 p1 [Y:B018] p2 []",
        "5.p1 x B018 1:p1{c 2; j deck 3}",
        "5.p1/1 p1 [Y:B018] p2 [] shared junk(3,3,3,3,3,3,3,3,3,3)",
    );
    check(
        "5.p1 p1 [Y:B018] p2 []",
        "5.p1 x B018 1:p1{-}",
        "5.p1/1 p1 [Y:B018] p2 []",
    );
}
