-- r1-death-novel: Death spoken to by one who carries a novel
--@include mgroom
u.giveobj(obj.new("novel"));
des.monster({ id = "Death", coord = {11,5}, peaceful = true });
