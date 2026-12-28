-- bn-steed: she dies on her pony
--@include mgroom
u.clear_inventory();
u.giveobj(obj.new("wand of death"));
des.monster({ id = "pony", x = 11, y = 5, peaceful = 1, inventory = function() end, asleep = 0 });
des.stair("up", 10, 9);
