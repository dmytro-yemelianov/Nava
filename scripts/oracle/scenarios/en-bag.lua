-- en-bag: a filled bag, a box in a box and a known spell
--@include endbase
u.clear_inventory();
local bag = obj.new("uncursed bag of holding");
local box = obj.new("large box");
local inner = obj.new("chest");
inner:addcontent(obj.new("uncursed ring of regeneration"));
inner:addcontent(obj.new("12 gold pieces"));
box:addcontent(inner);
box:addcontent(obj.new("uncursed potion of healing"));
bag:addcontent(box);
bag:addcontent(obj.new("uncursed scroll of light"));
u.giveobj(bag);
u.giveobj(obj.new("wand of death"));
