-- w1-walls-drawbridge: a raised drawbridge
--@include mgroom
--@include m8b
des.terrain(u.ux+1, u.uy, "-"); des.drawbridge({ x=u.ux+1, y=u.uy-1, dir="south", state="closed" });
