-- m8b (O1): at(name, dx, dy) lays an object on the square that far from the
-- hero, give(name) hands her one, ter(c, dx, dy) makes the square
function at(name, dx, dy) obj.new(name):placeobj(u.ux + dx, u.uy + (dy or 0)); end
function give(name) u.giveobj(obj.new(name)); end
function ter(c, dx, dy) des.terrain(u.ux + dx, u.uy + (dy or 0), c); end
