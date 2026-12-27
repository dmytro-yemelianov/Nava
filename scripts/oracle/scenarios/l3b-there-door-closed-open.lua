-- l3b-there-door-closed-open: door-closed: Open the door
--@include mgroom
--@include m8b
des.terrain(u.ux+1, u.uy-1, "|"); des.terrain(u.ux+1, u.uy+1, "|"); des.door({ x = u.ux+1, y = u.uy, state = "closed" });give("uncursed skeleton key");
