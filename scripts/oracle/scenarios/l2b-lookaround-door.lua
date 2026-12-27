-- l2b-lookaround-door: #lookaround with a door and a room behind
--@include mgroom
--@include m8b
des.terrain(u.ux+2, u.uy-3, "|"); for y=-3,3 do des.terrain(u.ux+3, u.uy+y, "|") end; des.door({ x = u.ux+3, y = u.uy, state = "open" });des.monster({ id = "newt", x = u.ux+5, y = u.uy+0, asleep = 1 });
