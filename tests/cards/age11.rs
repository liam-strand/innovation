use crate::check;

#[test]
fn b111_space_traffic() {
    // p1 repeats until nobody has more points.
    check(
        "5.p1 p1 [R:B001,B002,B003,B016,B017 G:B111] p2 [] score(B018)",
        "5.p1 x B111 1:p1{d11=B106; t B106; s B106; kR/}",
        "5.p1/1 p1 [R/:B001,B002,B003,B016,B017 G:B111] score(B106) p2 [] score(B018)",
    );
    check(
        "5.p1 p1 [G:B111] p2 []",
        "5.p1 x B111 1:p1{d11=B110; t B110}\n# p2 (elimination)",
        "5.p1 p2 [] shared junk(B110,B111)",
    );
}

#[test]
fn b112_climatology() {
    check(
        "5.p1 p1 [B:B112] score(B002,B106) p2 [R:B001 G:B009 B:B012 P:B015]",
        "5.p1 x B112 1:!p2{p1{c :authority}; r B009,B001} 2:p1{r B112; r B106}",
        "5.p1/1 p1 [] score(B002) p2 [B:B012 P:B015]",
    );
}
