-- v1-loot-water: hliquid: looting on water
--@include mgroom
u.giveobj(obj.new("uncursed pair of water walking boots"));
des.terrain(11, 5, "}");
des.object({ id = "large box", x = 11, y = 5, locked = 0 });
