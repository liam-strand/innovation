use crate::check;

#[test]
fn b106_astrogeology() {
    // The drawn card is red, so all but the top four red cards come to hand.
    check(
        "5.p1 p1 [R:B106,B001,B002,B003,B016] p2 []",
        "5.p1 x B106 1:p1{d11=B107; v B107; kR/; > B016 hand}",
        "5.p1/1 p1 [R/:B106,B001,B002,B003] hand(B016,B107) p2 []",
    );
    // That makes eight cards in hand.
    check(
        "5.p1 p1 [R:B106,B001,B002,B003,B016] hand(B004,B005,B007,B008,B009,B010) p2 []",
        "5.p1 x B106 1:p1{d11=B107; v B107; kR/; > B016 hand}\n# p1 (effect)",
        "5.p1 p1 [R/:B106,B001,B002,B003] \
         hand(B004,B005,B007,B008,B009,B010,B016,B107) p2 []",
    );
    // Already aslant, so nothing is transferred. Seven cards don't win.
    check(
        "5.p1 p1 [R/:B106,B001,B002,B003,B016] hand(B004,B005,B007,B008,B009,B010) p2 []",
        "5.p1 x B106 1:p1{d11=B107; v B107}",
        "5.p1/1 p1 [R/:B106,B001,B002,B003,B016] \
         hand(B004,B005,B007,B008,B009,B010,B107) p2 []",
    );
}

#[test]
fn b107_fusion() {
    // 11, then 10, then 9, of which there is no top card.
    check(
        "5.p1 p1 [R:B107 B:B113,B103] p2 []",
        "5.p1 x B107 1:p1{s B113; c 10; s B103; c 9}",
        "5.p1/1 p1 [R:B107] score(B103,B113) p2 []",
    );
    // All the way down. From 2 only 1 can be chosen, and below 1 nothing.
    check(
        "5.p1 p1 [R:B107 B:B113,B092,B073,B052,B032,B022,B012] p2 []",
        "5.p1 x B107 1:p1{s B113; c 9; s B092; c 7; s B073; c 5; s B052; c 3; s B032; \
         c 2; s B022; c 1; s B012}",
        "5.p1/1 p1 [R:B107] score(B012,B022,B032,B052,B073,B092,B113) p2 []",
    );
}

#[test]
fn b108_near_field_comm() {
    // The 1s move over, and one of p1's highest cards is executed.
    check(
        "5.p1 p1 [Y:B108] score(B012) p2 [] score(B001,B002,B016)",
        "5.p1 x B108 1:!p2{p1{c 1}; > B001,B002 p1.score} \
         2:p1{v B012; x B012 1:p1{d2=B017}}",
        "5.p1/1 p1 [Y:B108] hand(B017) score(B001,B002,B012) p2 [] score(B016)",
    );
    // No card of that value, and nothing to execute.
    check(
        "5.p1 p1 [Y:B108] p2 [] score(B016)",
        "5.p1 x B108 1:!p2{p1{c 5}}",
        "5.p1/1 p1 [Y:B108] p2 [] score(B016)",
    );
    // The demand on the executed card is ignored.
    check(
        "5.p1 p1 [Y:B108] score(B001) p2 [] hand(B016) shared available(2)",
        "5.p1 x B108 1:!p2{p1{c 5}} 2:p1{v B001; x B001 2:p1{j 2}}",
        "5.p1/1 p1 [Y:B108] score(B001) p2 [] hand(B016) shared junk(2)",
    );
}

#[test]
fn b109_reclamation() {
    // 4+3+2 makes a 5. It's yellow, and there are only two yellow cards, which
    // make an 8 and no more repeats.
    check(
        "5.p1 p1 [R:B086,B036,B026,B016 Y:B109] p2 []",
        "5.p1 x B109 1:p1{r B036,B026,B016; d5=B049; m B049; r B049,B109; d8=B078; m B078}",
        "5.p1/1 p1 [R:B086 Y:B078] p2 []",
    );
    // Half of 3, rounded up.
    check(
        "5.p1 p1 [R:B016,B001 Y:B109] p2 []",
        "5.p1 x B109 1:p1{r B016,B001; d2=B017; m B017}",
        "5.p1/1 p1 [R:B017 Y:B109] p2 []",
    );
    // Without red cards, the value is 0, which draws a 1.
    check(
        "5.p1 p1 [Y:B109] p2 []",
        "5.p1 x B109 1:p1{d1=B004; m B004}",
        "5.p1/1 p1 [Y:B004,B109] p2 []",
    );
}

#[test]
fn b110_hypersonics() {
    // There are two top 3s and two top 1s; p2 picks the 3s. The covered 1
    // doesn't count.
    check(
        "5.p1 p1 [G:B110] p2 [R:B026,B001 Y:B029 G:B009 B:B012,B032] \
         hand(B004,B017,B036) score(B027,B052)",
        "5.p1 x B110 1:!p2{r B029,B026,B004,B017,B027}",
        "5.p1/1 p1 [G:B110] p2 [R:B001 G:B009 B:B012,B032] hand(B036) score(B052)",
    );
    // No two top cards share a value, so nothing happens at all.
    check(
        "5.p1 p1 [G:B110] p2 [R:B026 G:B009] hand(B004) score(B001)",
        "5.p1 x B110",
        "5.p1/1 p1 [G:B110] p2 [R:B026 G:B009] hand(B004) score(B001)",
    );
    // Unseen 1s from both places. An age alone means the hand.
    check(
        "5.p1 p1 [G:B110] p2 [R:B001 B:B012] hand(1) score(1)",
        "5.p1 x B110 1:!p2{r B001,B012,1,1@score}",
        "5.p1/1 p1 [G:B110] p2 []",
    );
}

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

#[test]
fn b113_solar_sailing() {
    // Not aslant yet: down to four cards, then splay.
    check(
        "5.p1 p1 [B:B113,B092,B073,B052,B032] p2 []",
        "5.p1 x B113 1:p1{d11=B112; m B112; r B052,B032; kB/}",
        "5.p1/1 p1 [B/:B112,B113,B092,B073] p2 []",
    );
    // Aslant already: nothing is returned, and six cards win.
    check(
        "5.p1 p1 [B/:B113,B092,B073,B052,B032] p2 []",
        "5.p1 x B113 1:p1{d11=B112; m B112}\n# p1 (effect)",
        "5.p1 p1 [B/:B112,B113,B092,B073,B052,B032] p2 []",
    );
    // A single card can't be splayed.
    check(
        "5.p1 p1 [B:B113] p2 []",
        "5.p1 x B113 1:p1{d11=B115; m B115}",
        "5.p1/1 p1 [B:B113 P:B115] p2 []",
    );
}

#[test]
fn b114_escapism() {
    check(
        "5.p1 p1 [P:B114] hand(B001,B002,B007,B026) p2 [] shared available(2)",
        "5.p1 x B114 1:p1{v B001; j B001; r B002,B007; d1=B004; d1=B005; d1=B008; \
         x B001 2:p1{j 2}}",
        "5.p1/1 p1 [P:B114] hand(B004,B005,B008,B026) p2 [] shared junk(B001,2)",
    );
    // With an empty hand, the value is 0, which draws 1s.
    check(
        "5.p1 p1 [P:B114] p2 []",
        "5.p1 x B114 1:p1{d1=B004; d1=B005; d1=B008}",
        "5.p1/1 p1 [P:B114] hand(B004,B005,B008) p2 []",
    );
}

#[test]
fn b115_whataboutism() {
    // Archery, Medicine and City States have demands; the Monotheism under
    // City States doesn't count.
    check(
        "5.p1 p1 [P:B115] score(B106) \
         p2 [R:B001 Y:B029,B038 G:B009 B:B010 P:B013,B024] hand(B004) score(B002,B016)",
        "5.p1 x B115 1:!p2{> B001,B029,B013 p1.board; w B002,B016 <> B106}",
        "5.p1/1 p1 [R:B001 Y:B029 P:B013,B115] score(B002,B016) \
         p2 [Y:B038 G:B009 B:B010 P:B024] hand(B004) score(B106)",
    );
    // The exchange happens even if one side is empty.
    check(
        "5.p1 p1 [P:B115] score(B106) p2 [R:B001]",
        "5.p1 x B115 1:!p2{> B001 p1.board; w <> B106}",
        "5.p1/1 p1 [R:B001 P:B115] p2 [] score(B106)",
    );
    // Nothing to transfer, so no exchange.
    check(
        "5.p1 p1 [P:B115] score(B106) p2 [G:B009] score(B002)",
        "5.p1 x B115",
        "5.p1/1 p1 [P:B115] score(B106) p2 [G:B009] score(B002)",
    );
}
