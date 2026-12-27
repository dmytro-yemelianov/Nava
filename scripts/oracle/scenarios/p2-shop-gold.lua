--@include shoproom
nh.debug_flags({ mongen = true, hunger = false, overwrite_stairs = true });
des.reset_level(); des.level_flags("noflip", "nomongen");
des.level_init({ style = "solidfill", fg = " " });
shoproom("shop", "open");

des.finalize_level();
u.clear_inventory();
u.giveobj(obj.new("uncursed apple")); u.giveobj(obj.new("uncursed orange")); u.giveobj(obj.new("uncursed +0 dagger")); u.giveobj(obj.new("uncursed potion of booze")); u.giveobj(obj.new("500 gold pieces"));
