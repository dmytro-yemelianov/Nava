-- sc-grave-empty: a grave opened with an empty list: the draws of today
--@include endbase
u.clear_inventory();
u.giveobj(obj.new("uncursed pick-axe"));
des.grave({ x = 10, y = 5, text = "Old" });
