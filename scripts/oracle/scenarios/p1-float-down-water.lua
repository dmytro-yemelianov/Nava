-- p1-float-down-water: the levitation ends over water: she crawls out and picks up there
--@include mgroom
--@include m8b
for dx=-1,0 do for dy=-1,1 do if not (dx==0 and dy==0) then at("uncursed apple", dx, dy) end end end; ter("}", 1); ter("}", 2);
give("uncursed ring of levitation");
