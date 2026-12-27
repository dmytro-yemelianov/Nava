-- bn-rise-vampire: a vampire kills her: the risen monster wears her things
--@include endbase
u.clear_inventory();
u.giveobj(obj.new("uncursed leather armor"));
u.giveobj(obj.new("uncursed dagger"));
des.stair("up", 10, 9);
u.uhp = 1;
