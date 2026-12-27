-- me-mimic: a mimic on a square she never saw
nh.debug_flags({ mongen = true, hunger = false, overwrite_stairs = true });
des.reset_level();
des.level_flags("noflip", "nomongen");
des.level_init({ style = "solidfill", fg = ".", lit = true });
des.teleport_region({ region = {10,5,10,5}, region_islev = true, dir = "both" });
des.finalize_level();
for k, v in pairs(nh.stairways()) do des.terrain(v.x, v.y, "."); end
u.clear_inventory();
des.terrain(selection.line(16,2,16,8), "|");
des.monster({ id = "giant mimic", x = 20, y = 5 });
u.giveobj(obj.new("blessed scroll of magic mapping"));
