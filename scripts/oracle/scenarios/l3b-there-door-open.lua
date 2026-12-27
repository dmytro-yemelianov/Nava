-- l3b-there-door-open: a door-open
--@include mgroom
--@include m8b
des.terrain(u.ux+1, u.uy-1, "|"); des.terrain(u.ux+1, u.uy+1, "|"); des.door({ x = u.ux+1, y = u.uy, state = "open" });give("uncursed skeleton key");
