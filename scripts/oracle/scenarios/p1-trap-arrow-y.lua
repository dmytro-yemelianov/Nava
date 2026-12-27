-- p1-trap-arrow-y: the burden question answered yes on a trap's square
--@include mgroom
--@include m8b
give("90 uncursed rocks");at("uncursed plate mail", 1); des.trap({ type="arrow", x=u.ux+1, y=u.uy });
