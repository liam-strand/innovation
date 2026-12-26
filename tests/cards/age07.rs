use crate::check;

#[test]
fn b073_publications() {
    check(
        "5.p1 p1 [B:B073,B012] p2 []",
        "5.p1 x B073 1:p1{kB^} 2:p1{j *World}",
        "5.p1/1 p1 [B^:B073,B012] p2 [] shared junk(*World)",
    );
    check(
        "5.p1 p1 [B:B073] p2 [] shared junk(*World)",
        "5.p1 x B073 2:p1{> *World available}",
        "5.p1/1 p1 [B:B073] p2 []",
    );
}
