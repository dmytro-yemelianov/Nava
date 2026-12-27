-- p1-trap-pit: a pit first, then the burden question
--@include mgroom
--@include m8b
give("90 uncursed rocks");at("uncursed plate mail", 1); des.trap({ type="pit", x=u.ux+1, y=u.uy });
