-- en-cat: a cat in its box is drawn once at the end
--@include endbase
u.clear_inventory();
u.giveobj(obj.new("wand of death"));
des.object({ id = "large box", spe = 1, x = 10, y = 5, contents = function() des.object({ id = "corpse", montype = "housecat" }) end });
