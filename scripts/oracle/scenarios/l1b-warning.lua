-- l1b-warning: a monster sensed through a wall by warning
--@include mgroom
--@include m8b
for y=-5,5 do des.terrain(u.ux+3, u.uy+y, "|") end;
des.monster({ id = "ice troll", x = u.ux+6, y = u.uy+0, asleep = 1 });
