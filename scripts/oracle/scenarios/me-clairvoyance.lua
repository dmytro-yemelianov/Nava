-- me-clairvoyance: clairvoyance marks the map
nh.debug_flags({ mongen = true, hunger = false, overwrite_stairs = true });
des.reset_level();
des.level_flags("noflip", "nomongen");
des.level_init({ style = "solidfill", fg = ".", lit = false });
des.teleport_region({ region = {10,5,10,5}, region_islev = true, dir = "both" });
des.finalize_level();
for k, v in pairs(nh.stairways()) do des.terrain(v.x, v.y, "."); end
u.clear_inventory();
des.terrain(selection.line(16,2,16,8), "|");
des.object({ id = "statue", montype = "newt", x = 20, y = 6 });
des.monster({ id = "newt", x = 22, y = 4 });
u.uen = 100; u.uenmax = 100;
