use crate::check;

#[test]
fn b028_machinery() {
    check(
        "5.p1 p1 [Y:B028] hand(B002,B026,B027) p2 [] hand(B001,B012)",
        "5.p1 x B028 1:!p2{w B012,B001 <> B026,B027} 2:p1{s B001}",
        "5.p1/1 p1 [Y:B028] hand(B002,B012) score(B001) p2 [] hand(B026,B027)",
    );
    check(
        "5.p1 p1 [R:B001,B002 Y:B028] p2 []",
        "5.p1 x B028 3:p1{kR<}",
        "5.p1/1 p1 [R<:B001,B002 Y:B028] p2 []",
    );
}

#[test]
fn b035_feudalism() {
    check(
        "5.p1 p1 [P:B035] p2 [] hand(B001,B012) achievements(*World)",
        "5.p1 x B035 1:!p2{> B001 p1.hand; j *Monument,*Empire,*Wonder,*Universe}",
        "5.p1/1 p1 [P:B035] hand(B001) p2 [] hand(B012) achievements(*World) \
         shared junk(*Monument,*Empire,*Wonder,*Universe)",
    );
    check(
        "5.p1 p1 [P:B035,B013] p2 [] hand(B012)",
        "5.p1 x B035 2:p1{kP<; d3=B026}",
        "5.p1/1 p1 [P<:B035,B013] hand(B026) p2 [] hand(B012)",
    );
}
