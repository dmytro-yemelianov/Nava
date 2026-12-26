-- e1-protected: ^X: protection bought from a priest
nh.debug_flags({ mongen = true, hunger = false, overwrite_stairs = true });
des.reset_level();
des.level_flags("noflip", "nomongen");
des.level_init({ style = "solidfill", fg = " " });
des.map([[
------
|....|
------
]]);
des.teleport_region({ region = {01,01,01,01}, dir = "both" });
des.region({ region = {01,01,04,01}, lit = 1, type = "temple", filled = 1 });
des.altar({ x = 03, y = 01, align = "neutral", type = "shrine" });
des.finalize_level();
u.clear_inventory();
u.giveobj(obj.new("600 gold pieces"));
