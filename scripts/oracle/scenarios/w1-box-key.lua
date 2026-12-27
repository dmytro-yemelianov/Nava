-- w1-box-key: autounlock:apply-key at a locked box
--@include mgroom
--@include m8b
des.object({ id = "chest", x = u.ux+1, y = u.uy, locked = true, trapped = false, contents = function() des.object("apple"); end });give("uncursed lock pick");
