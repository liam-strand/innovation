use crate::check;

#[test]
fn b087_fission() {
    // Robotics is red: everything goes but achievements, and that's it.
    check(
        "5.p1 p1 [R:B087,B001] hand(B002) achievements(1) p2 [B:B012] score(B003)",
        "5.p1 x B087 1:!p2{d10=B097; v B097; j B097,B003,B012,B002,B087,B001}",
        "5.p1/1 p1 [] achievements(1) p2 [] shared junk(B001,B002,B003,B012,B087,B097)",
    );
    check(
        "5.p1 p1 [R:B087] p2 [B:B012]",
        "5.p1 x B087 1:!p2{d10=B100; v B100} 2:p1{r B012; d10=B096}",
        "5.p1/1 p1 [R:B087] hand(B096) p2 [] hand(B100)",
    );
}

#[test]
fn b092_computers() {
    check(
        "5.p1 p1 [B:B092] p2 []",
        "5.p1 x B092 2:p1{d10=B104; m B104; x B104 1:p1{d10=B096; s B096}}",
        "5.p1/1 p1 [B:B092 P:B104] score(B096) p2 []",
    );
    // Software executes yet another card, which earns a chain achievement.
    check(
        "5.p1 p1 [B:B092] p2 []",
        "5.p1 x B092 2:p1{d10=B103; m B103; x B103 1:p1{d10=B096; s B096} \
         2:p1{d9=B086; m B086; d9=B090; m B090; d11=B106; a B106; x B090}}",
        "5.p1/1 p1 [R:B086 G:B090 B:B103,B092] score(B096) achievements(11) p2 []",
    );
}
