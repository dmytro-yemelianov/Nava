-- en-ascend: she offers the Amulet on the astral altar
--@include endbase
u.clear_inventory();
des.altar({ x = 10, y = 5, align = "neutral", type = "altar" });
u.giveobj(obj.new("Amulet of Yendor"));
des.finalize_level();
