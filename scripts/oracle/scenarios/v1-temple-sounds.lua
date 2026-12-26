-- v1-temple-sounds: the sounds of a temple while hallucinating
nh.debug_flags({ mongen = true, hunger = false, overwrite_stairs = true });
des.reset_level();
des.level_flags("noflip", "nomongen");
des.level_init({ style = "solidfill", fg = " " });
des.map([[
---------
|...|...|
---------
]]);
des.teleport_region({ region = {01,01,01,01}, dir = "both" });
des.region({ region = {05,01,07,01}, lit = 1, type = "temple", filled = 1 });
des.altar({ x = 06, y = 01, align = "neutral", type = "shrine" });
des.finalize_level();
u.clear_inventory();
u.giveobj(obj.new("600 gold pieces"));
