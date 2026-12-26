-- v1-drawbridge: a wand of opening at a drawbridge over a moat
--@include mgroom
des.terrain(11, 5, "L");
des.terrain(12, 5, "|");
des.drawbridge({ x = 11, y = 5, dir = "east", state = "open" });
u.giveobj(obj.new("wand of striking"));
