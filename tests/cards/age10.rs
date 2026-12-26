use crate::check;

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
