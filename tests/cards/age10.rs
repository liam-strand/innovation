use crate::check;

#[test]
fn b096_miniaturization() {
    // Three cards of two different values in the score pile: two 10s.
    check(
        "5.p1 p1 [R:B096] hand(B007,B097) score(B004,B016,B017) p2 []",
        "5.p1 x B096 1:p1{r B097; d10=B098; d10=B099}",
        "5.p1/1 p1 [R:B096] hand(B007,B098,B099) score(B004,B016,B017) p2 []",
    );
    // A 10 with nothing in the score pile draws nothing.
    check(
        "5.p1 p1 [R:B096] hand(B097) p2 []",
        "5.p1 x B096 1:p1{r B097}",
        "5.p1/1 p1 [R:B096] p2 []",
    );
    // An 11 goes back to its deck, and the whole deck is junked.
    check(
        "5.p1 p1 [R:B096] hand(B106) score(B004) p2 []",
        "5.p1 x B096 1:p1{r B106; j deck 11}",
        "5.p1/1 p1 [R:B096] score(B004) p2 [] shared junk(B106,11,11,11,11,11,11,11,11,11)",
    );
    // Any other value does no more, and there may be nothing to return.
    check(
        "5.p1 p1 [R:B096] hand(B007) score(B004) p2 []",
        "5.p1 x B096 1:p1{r B007}",
        "5.p1/1 p1 [R:B096] score(B004) p2 []",
    );
    check(
        "5.p1 p1 [R:B096] score(B004) p2 []",
        "5.p1 x B096",
        "5.p1/1 p1 [R:B096] score(B004) p2 []",
    );
}

#[test]
fn b097_robotics() {
    // The Internet has efficiency, so is self-executed: there's no green card
    // left to splay, but the rest happens.
    check(
        "5.p1 p1 [R:B097 G:B009] p2 []",
        "5.p1 x B097 1:p1{s B009} 2:p1{d10=B105; m B105; x B105 \
         2:p1{d10=B096; s B096} 3:p1{d10=B099; m B099; d10=B100; m B100}}",
        "5.p1/1 p1 [R:B097 Y:B099 G:B100 P:B105] score(B009,B096) p2 []",
    );
    // Globalization has industry. Its demand is ignored.
    check(
        "5.p1 p1 [R:B097] p2 [Y:B004]",
        "5.p1 x B097 2:p1{d10=B098; m B098; x B098 2:p1{d11=B107; m B107}}",
        "5.p1/1 p1 [R:B107,B097 Y:B098] p2 [Y:B004]",
    );
    // Stem Cells has neither. No green card to score either.
    check(
        "5.p1 p1 [R:B097] p2 []",
        "5.p1 x B097 2:p1{d10=B099; m B099}",
        "5.p1/1 p1 [R:B097 Y:B099] p2 []",
    );
}

#[test]
fn b098_globalization() {
    // p2 picks which of the two cards with health to return. Then nobody has
    // more health than industry, but nobody has points either.
    check(
        "5.p1 p1 [Y:B098] p2 [Y:B004 G:B007 B:B012]",
        "5.p1 x B098 1:!p2{r B007} 2:p1{d11=B107; m B107}",
        "5.p1/1 p1 [R:B107 Y:B098] p2 [Y:B004 B:B012]",
    );
    // Without the returned card, p2 has no health left, and p1 leads.
    check(
        "5.p1 p1 [Y:B098] score(B001) p2 [Y:B004]",
        "5.p1 x B098 1:!p2{r B004} 2:p1{d11=B107; m B107}\n# p1 (effect)",
        "5.p1 p1 [R:B107 Y:B098] score(B001) p2 []",
    );
    // The player with the most points needn't be the one using the card. As
    // much health as industry is not more.
    check(
        "5.p1 p1 [Y:B098] p2 [Y:B058] score(B016)",
        "5.p1 x B098 1:!p2{r B058} 2:p1{d11=B107; m B107}\n# p2 (effect)",
        "5.p1 p1 [R:B107 Y:B098] p2 [] score(B016)",
    );
    // Returning the top card uncovers Medicine, so p2 still has health.
    check(
        "5.p1 p1 [Y:B098] score(B016) p2 [Y>:B004,B029]",
        "5.p1 x B098 1:!p2{r B004} 2:p1{d11=B107; m B107}",
        "5.p1/1 p1 [R:B107 Y:B098] score(B016) p2 [Y:B029]",
    );
    // A tie for the most points.
    check(
        "5.p1 p1 [Y:B098] score(B004) p2 [] score(B001)",
        "5.p1 x B098 2:p1{d11=B107; m B107}",
        "5.p1/1 p1 [R:B107 Y:B098] score(B004) p2 [] score(B001)",
    );
}

#[test]
fn b099_stem_cells() {
    check(
        "5.p1 p1 [Y:B099] hand(B001,B016) p2 []",
        "5.p1 x B099 1:p1{c yes; s B001,B016} 2:p1{d11=B107}",
        "5.p1/1 p1 [Y:B099] hand(B107) score(B001,B016) p2 []",
    );
    check(
        "5.p1 p1 [Y:B099] hand(B001,B016) p2 []",
        "5.p1 x B099 1:p1{-} 2:p1{d11=B107}",
        "5.p1/1 p1 [Y:B099] hand(B001,B016,B107) p2 []",
    );
    check(
        "5.p1 p1 [Y:B099] p2 []",
        "5.p1 x B099 2:p1{d11=B107}",
        "5.p1/1 p1 [Y:B099] hand(B107) p2 []",
    );
}

#[test]
fn b100_databases() {
    // The highest achievement is a 2; p2 chooses which two cards go.
    check(
        "5.p1 p1 [G:B100] p2 [] score(B001,B002,B016) achievements(B004,B017,*Monument)",
        "5.p1 x B100 1:!p2{r B001,B016}",
        "5.p1/1 p1 [G:B100] p2 [] score(B002) achievements(1,2,*Monument)",
    );
    // Fewer cards than that.
    check(
        "5.p1 p1 [G:B100] p2 [] score(B001) achievements(B026)",
        "5.p1 x B100 1:!p2{r B001}",
        "5.p1/1 p1 [G:B100] p2 [] achievements(3)",
    );
    // A special achievement has no value.
    check(
        "5.p1 p1 [G:B100] p2 [] score(B001) achievements(*Monument)",
        "5.p1 x B100",
        "5.p1/1 p1 [G:B100] p2 [] score(B001) achievements(*Monument)",
    );
}

#[test]
fn b101_self_service() {
    // Two achievements against one, special ones included.
    check(
        "5.p1 p1 [G:B101] achievements(B001,*Monument) p2 [] achievements(B002)",
        "5.p1 x B101\n# p1 (effect)",
        "5.p1 p1 [G:B101] achievements(1,*Monument) p2 [] achievements(1)",
    );
    // Nothing is twice as many as nothing.
    check(
        "5.p1 p1 [G:B101] p2 []",
        "5.p1 x B101\n# p1 (effect)",
        "5.p1 p1 [G:B101] p2 []",
    );
    // Not enough against p3, so p1 self-executes Writing instead.
    check(
        "5.p1 p1 [G:B101 B:B012] achievements(B001,B002) p2 [] achievements(B003) \
         p3 [] achievements(B004,B005)",
        "5.p1 x B101 2:p1{x B012 1:p1{d2=B017}}",
        "5.p1/1 p1 [G:B101 B:B012] hand(B017) achievements(1,1) \
         p2 [] achievements(1) p3 [] achievements(1,1)",
    );
    // With a choice of top cards.
    check(
        "5.p1 p1 [Y:B099 G:B101 B:B012] p2 [] achievements(B003)",
        "5.p1 x B101 2:p1{x B012 1:p1{d2=B017}}",
        "5.p1/1 p1 [Y:B099 G:B101 B:B012] hand(B017) p2 [] achievements(1)",
    );
    // No other top card.
    check(
        "5.p1 p1 [G:B101,B009] p2 [] achievements(B003)",
        "5.p1 x B101",
        "5.p1/1 p1 [G:B101,B009] p2 [] achievements(1)",
    );
}

#[test]
fn b101_self_service_under_the_chain_rule() {
    // The achievement comes before p1 chooses a card.
    check(
        "5.p1 p1 [Y:B099 B:B092] p2 [] achievements(B001)",
        "5.p1 x B092 2:p1{d10=B101; m B101; x B101 2:p1{d11=B106; a B106; \
         x B099 2:p1{d11=B107}}}",
        "5.p1/1 p1 [Y:B099 G:B101 B:B092] hand(B107) achievements(11) p2 [] achievements(1)",
    );
    // With no 11 left, the achievement ends the game before that.
    check(
        "5.p1 p1 [Y:B099 B:B092] score(B001) p2 [] achievements(B002) \
         shared junk(B106,B107,B108,B109,B110,B111,B112,B113,B114,B115)",
        "5.p1 x B092 2:p1{d10=B101; m B101; x B101 2:p1{}}\n# p1 (score)",
        "5.p1 p1 [Y:B099 G:B101 B:B092] score(B001) p2 [] achievements(1) \
         shared junk(11,11,11,11,11,11,11,11,11,11)",
    );
}

#[test]
fn b102_bioengineering() {
    // p1 takes Clothing from p3 rather than Agriculture from p2, which leaves
    // p2 alone with health.
    check(
        "5.p1 p1 [B:B102] p2 [Y:B004] p3 [G:B007]",
        "5.p1 x B102 1:p1{s B007}\n# p2 (effect)",
        "5.p1 p1 [B:B102] score(B007) p2 [Y:B004] p3 []",
    );
    // Both still have at least two health, so nobody wins.
    check(
        "5.p1 p1 [Y:B099 B:B102] p2 [Y:B004 G:B007]",
        "5.p1 x B102 1:p1{s B007}",
        "5.p1/1 p1 [Y:B099 B:B102] score(B007) p2 [Y:B004]",
    );
    // Nothing to score; p1 has the most health and p2 fewer than two.
    check(
        "5.p1 p1 [Y:B004 B:B102] p2 []",
        "5.p1 x B102\n# p1 (effect)",
        "5.p1 p1 [Y:B004 B:B102] p2 []",
    );
    // A tie for the most.
    check(
        "5.p1 p1 [B:B102] p2 []",
        "5.p1 x B102",
        "5.p1/1 p1 [B:B102] p2 []",
    );
}

#[test]
fn b103_software() {
    check(
        "5.p1 p1 [B:B103] p2 []",
        "5.p1 x B103 1:p1{d10=B096; s B096} \
         2:p1{d9=B086; m B086; d9=B090; m B090; x B090}",
        "5.p1/1 p1 [R:B086 G:B090 B:B103] score(B096) p2 []",
    );
}

#[test]
fn b104_a_i() {
    // The Software on p2's board counts. p1 has just scored ten points.
    check(
        "5.p1 p1 [R:B097 P:B104] p2 [B:B103]",
        "5.p1 x B104 1:p1{d10=B096; s B096}\n# p2 (effect)",
        "5.p1 p1 [R:B097 P:B104] score(B096) p2 [B:B103]",
    );
}

#[test]
fn b105_the_internet() {
    check(
        "5.p1 p1 [G:B009,B008 P:B105] p2 []",
        "5.p1 x B105 1:p1{kG^} 2:p1{d10=B096; s B096} \
         3:p1{d10=B097; m B097; d10=B099; m B099}",
        "5.p1/1 p1 [R:B097 Y:B099 G^:B009,B008 P:B105] score(B096) p2 []",
    );
    check(
        "5.p1 p1 [G:B009,B008 P:B105] p2 []",
        "5.p1 x B105 1:p1{-} 2:p1{d10=B096; s B096} \
         3:p1{d10=B097; m B097; d10=B099; m B099}",
        "5.p1/1 p1 [R:B097 Y:B099 G:B009,B008 P:B105] score(B096) p2 []",
    );
    // A single green card can't be splayed.
    check(
        "5.p1 p1 [G:B009 P:B105] p2 []",
        "5.p1 x B105 2:p1{d10=B096; s B096} 3:p1{d10=B097; m B097; d10=B099; m B099}",
        "5.p1/1 p1 [R:B097 Y:B099 G:B009 P:B105] score(B096) p2 []",
    );
}
