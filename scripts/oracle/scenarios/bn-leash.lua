-- bn-leash: a little dog on a leash
--@include endbase
u.clear_inventory();
u.giveobj(obj.new("uncursed leash"));
u.giveobj(obj.new("wand of death"));
des.monster({ id = "little dog", x = 11, y = 5, peaceful = 1, asleep = 0 });
des.stair("up", 10, 9);
