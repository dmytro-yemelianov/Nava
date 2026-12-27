--@include shoproom
nh.debug_flags({ mongen = true, hunger = false, overwrite_stairs = true });
des.reset_level(); des.level_flags("noflip", "nomongen");
des.level_init({ style = "solidfill", fg = " " });
shoproom("shop", "open");
shop_object("potion of booze", 21, 4); shop_object("scroll of light", 21, 3); shop_object("food ration", 20, 4);
des.finalize_level();
u.clear_inventory();
u.giveobj(obj.new("uncursed potion of booze"));
