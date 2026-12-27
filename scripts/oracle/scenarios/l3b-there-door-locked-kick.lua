-- l3b-there-door-locked-kick: door-locked: Kick the door
--@include mgroom
--@include m8b
des.terrain(u.ux+1, u.uy-1, "|"); des.terrain(u.ux+1, u.uy+1, "|"); des.door({ x = u.ux+1, y = u.uy, state = "locked" });give("uncursed skeleton key");
