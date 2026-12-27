--@include shoproom
nh.debug_flags({ mongen = true, hunger = false, overwrite_stairs = true });
des.reset_level(); des.level_flags("noflip", "nomongen");
des.level_init({ style = "solidfill", fg = " " });
shoproom("shop", "open");
shop_object("food ration", 21, 4);
shop_object("orange", 20, 4);
u.clear_inventory(); u.giveobj(obj.new("uncursed apple"));
des.finalize_level();
