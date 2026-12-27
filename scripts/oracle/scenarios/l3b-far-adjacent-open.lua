-- l3b-far-adjacent-open: right click on an open door
--@include mgroom
--@include m8b
des.terrain(u.ux+1, u.uy-1, "|"); des.terrain(u.ux+1, u.uy+1, "|"); des.door({ x = u.ux+1, y = u.uy, state = "open" });
