-- bn-none-portal: none beside a portal on a level that is no branch
--@include endbase
u.clear_inventory();
u.giveobj(obj.new("wand of death"));
des.trap("magic portal", 20, 10);
des.stair("up", 10, 9);
