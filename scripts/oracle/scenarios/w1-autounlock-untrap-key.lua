-- w1-autounlock-untrap-key: autounlock:untrap+apply-key at a door: no, then the key
--@include mgroom
--@include m8b
des.terrain(u.ux+1, u.uy-1, "|"); des.terrain(u.ux+1, u.uy+1, "|"); des.door({ x = u.ux+1, y = u.uy, state = "locked" });give("uncursed lock pick");
