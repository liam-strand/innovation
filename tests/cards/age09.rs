use crate::check;

#[test]
fn b086_composites() {
    // p2 keeps one card of three, then picks between two equally high ones.
    check(
        "5.p1 p1 [R:B086] hand(B004) p2 [] hand(B001,B012,B016) score(B002,B026,B027)",
        "5.p1 x B086 1:!p2{> B001 p1.hand; > B016 p1.hand; > B027 p1.score}",
        "5.p1/1 p1 [R:B086] hand(B001,B004,B016) score(B027) p2 [] hand(B012) score(B002,B026)",
    );
    // A single card stays in hand, but the score pile still loses its highest.
    check(
        "5.p1 p1 [R:B086] p2 [] hand(B001) score(B002,B016)",
        "5.p1 x B086 1:!p2{> B016 p1.score}",
        "5.p1/1 p1 [R:B086] score(B016) p2 [] hand(B001) score(B002)",
    );
    check(
        "5.p1 p1 [R:B086] p2 []",
        "5.p1 x B086",
        "5.p1/1 p1 [R:B086] p2 []",
    );
}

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
fn b088_ecology() {
    check(
        "5.p1 p1 [Y:B088] hand(B001,B012) p2 []",
        "5.p1 x B088 1:p1{r B001; s B012; d10=B096; d10=B097} 2:p1{c yes; j deck 10}",
        "5.p1/1 p1 [Y:B088] hand(B096,B097) score(B012) p2 [] shared junk(10,10,10,10,10,10,10,10)",
    );
    // Nothing left to score, but the two cards are still drawn.
    check(
        "5.p1 p1 [Y:B088] hand(B001) p2 []",
        "5.p1 x B088 1:p1{r B001; d10=B096; d10=B097} 2:p1{-}",
        "5.p1/1 p1 [Y:B088] hand(B096,B097) p2 []",
    );
    check(
        "5.p1 p1 [Y:B088] hand(B001,B012) p2 []",
        "5.p1 x B088 1:p1{-} 2:p1{-}",
        "5.p1/1 p1 [Y:B088] hand(B001,B012) p2 []",
    );
}

#[test]
fn b089_suburbia() {
    check(
        "5.p1 p1 [Y:B089] hand(B001,B007,B012) p2 []",
        "5.p1 x B089 1:p1{t B001; t B012; d1=B002; s B002; d1=B003; s B003} 2:p1{-}",
        "5.p1/1 p1 [R:B001 Y:B089 B:B012] hand(B007) score(B002,B003) p2 []",
    );
    // Nothing tucked, so nothing scored. Suburbia itself isn't in the 9 deck.
    check(
        "5.p1 p1 [Y:B089] hand(B001) p2 []",
        "5.p1 x B089 1:p1{-} 2:p1{c yes; j deck 9}",
        "5.p1/1 p1 [Y:B089] hand(B001) p2 [] shared junk(9,9,9,9,9,9,9,9,9)",
    );
}

#[test]
fn b090_collaboration() {
    // p1 chooses which of the two cards to get.
    check(
        "5.p1 p1 [G:B090] p2 []",
        "5.p1 x B090 1:!p2{d9=B086; v B086; d9=B087; v B087; p1{> B087 p1.board}; m B086}",
        "5.p1/1 p1 [R:B087 G:B090] p2 [R:B086]",
    );
    // Nine green cards aren't enough.
    check(
        "5.p1 p1 [G:B090,B007,B008,B009,B020,B021,B030,B031,B040] p2 []",
        "5.p1 x B090 1:!p2{d9=B086; v B086; d9=B091; v B091; p1{> B086 p1.board}; m B091}",
        "5.p1/1 p1 [R:B086 G:B090,B007,B008,B009,B020,B021,B030,B031,B040] p2 [G:B091]",
    );
    // The card taken in the demand can be the tenth.
    check(
        "5.p1 p1 [G:B090,B007,B008,B009,B020,B021,B030,B031,B040] p2 []",
        "5.p1 x B090 1:!p2{d9=B086; v B086; d9=B091; v B091; p1{> B091 p1.board}; m B086}\n\
         # p1 (effect)",
        "5.p1 p1 [G:B091,B090,B007,B008,B009,B020,B021,B030,B031,B040] p2 [R:B086]",
    );
}

#[test]
fn b091_satellites() {
    // The 8s are all taken, so 9s are drawn. Genetics is then self-executed.
    check(
        "5.p1 p1 [R:B001,B002 G:B091 P:B013,B014] hand(B012,B016) p2 [] score(B076,B077,B078,B079,B080,B081,B082,B083,B084,B085)",
        "5.p1 x B091 1:p1{r B012,B016; kP^} 2:p1{d9=B086; d9=B088; d9=B093} \
         3:p1{m B093; x B093 1:p1{d11=B106; m B106; s B001,B002}}",
        "5.p1/1 p1 [R:B106 G:B091 B:B093 P^:B013,B014] hand(B086,B088) score(B001,B002) \
         p2 [] score(B076,B077,B078,B079,B080,B081,B082,B083,B084,B085)",
    );
    // Declining the splay, with nothing to return. Only the non-demand effect of
    // Fission is executed.
    check(
        "5.p1 p1 [G:B091 P:B013,B014] p2 [] score(B076,B077,B078,B079,B080,B081,B082,B083,B084,B085)",
        "5.p1 x B091 1:p1{-} 2:p1{d9=B087; d9=B088; d9=B089} \
         3:p1{m B087; x B087 2:p1{r B013; d10=B096}}",
        "5.p1/1 p1 [R:B087 G:B091 P:B014] hand(B088,B089,B096) p2 [] score(B076,B077,B078,B079,B080,B081,B082,B083,B084,B085)",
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

#[test]
fn b093_genetics() {
    // The whole pile under the new card is scored, and the splay goes with it.
    check(
        "5.p1 p1 [R<:B001,B002 B:B093] p2 []",
        "5.p1 x B093 1:p1{d11=B106; m B106; s B001,B002}",
        "5.p1/1 p1 [R:B106 B:B093] score(B001,B002) p2 []",
    );
    // Genetics itself can be underneath.
    check(
        "5.p1 p1 [B:B093,B012] p2 []",
        "5.p1 x B093 1:p1{d11=B112; m B112; s B093,B012}",
        "5.p1/1 p1 [B:B112] score(B012,B093) p2 []",
    );
    check(
        "5.p1 p1 [B:B093] p2 []",
        "5.p1 x B093 1:p1{d11=B106; m B106}",
        "5.p1/1 p1 [R:B106 B:B093] p2 []",
    );
}

#[test]
fn b094_services() {
    // All the 2s, then the only top card without health.
    check(
        "5.p1 p1 [R:B001 P:B094] p2 [] score(B002,B016,B017)",
        "5.p1 x B094 1:!p2{p1{c 2}; > B016,B017 p1.hand; > B001 hand}",
        "5.p1/1 p1 [P:B094] hand(B016,B017) p2 [] hand(B001) score(B002)",
    );
    // p2 picks which top card to take.
    check(
        "5.p1 p1 [R:B001 B:B012 P:B094] p2 [] score(B002)",
        "5.p1 x B094 1:!p2{p1{c 1}; > B002 p1.hand; > B012 hand}",
        "5.p1/1 p1 [R:B001 P:B094] hand(B002) p2 [] hand(B012)",
    );
    // A value p2 has none of: nothing comes back.
    check(
        "5.p1 p1 [R:B001 P:B094] p2 [] score(B002)",
        "5.p1 x B094 1:!p2{p1{c 5}}",
        "5.p1/1 p1 [R:B001 P:B094] p2 [] score(B002)",
    );
    // Services has health itself.
    check(
        "5.p1 p1 [P:B094] p2 [] score(B002)",
        "5.p1 x B094 1:!p2{p1{c 1}; > B002 p1.hand}",
        "5.p1/1 p1 [P:B094] hand(B002) p2 []",
    );
}

#[test]
fn b095_specialization() {
    // Only the top red card of each opponent, not p1's own.
    check(
        "5.p1 p1 [R:B003 P:B095] hand(B001) p2 [R:B016,B002] p3 [R:B017]",
        "5.p1 x B095 1:p1{v B001; > B016,B017 hand}",
        "5.p1/1 p1 [R:B003 P:B095] hand(B001,B016,B017) p2 [R:B002] p3 []",
    );
    // No opponent has that color.
    check(
        "5.p1 p1 [Y:B004,B005 P:B095] hand(B012) p2 [R:B002]",
        "5.p1 x B095 1:p1{v B012} 2:p1{kY^}",
        "5.p1/1 p1 [Y^:B004,B005 P:B095] hand(B012) p2 [R:B002]",
    );
    // Nothing to reveal, and the splay is declined.
    check(
        "5.p1 p1 [B:B010,B011 P:B095] p2 [R:B002]",
        "5.p1 x B095 2:p1{-}",
        "5.p1/1 p1 [B:B010,B011 P:B095] p2 [R:B002]",
    );
}
