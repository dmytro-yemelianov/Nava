-- w1-run-door: a rush stops in front of a door
--@include mgroom
--@include m8b
des.terrain(u.ux+4, u.uy-1, "|"); des.terrain(u.ux+4, u.uy+1, "|"); des.door({ x = u.ux+4, y = u.uy, state = "closed" });
