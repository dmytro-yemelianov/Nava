nh.debug_flags({ mongen = false, hunger = false, overwrite_stairs = true });
des.reset_level(); des.level_flags("noflip", "nomongen");
des.level_init({ style = "solidfill", fg = " " });
des.map({ x = 8, y = 3, map = [[
      #
      #
###########
      #
]] });
des.teleport_region({ region = {0,2,0,2}, region_islev = false, dir = "both" });
des.levregion({ region = {70,18,70,18}, region_islev = true, type = "branch" });
des.finalize_level();
