-- bn-gold: gold outside a shop
--@include endbase
u.clear_inventory();
u.giveobj(obj.new("500 gold pieces"));
u.giveobj(obj.new("wand of death"));
des.stair("up", 10, 9);
