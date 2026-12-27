-- w1-autounlock-untrap: autounlock:untrap alone asks nothing at a door (it goes through the key)
--@include mgroom
--@include m8b
des.terrain(u.ux+1, u.uy-1, "|"); des.terrain(u.ux+1, u.uy+1, "|"); des.door({ x = u.ux+1, y = u.uy, state = "locked" });
