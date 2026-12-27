-- p1-burden-container: taking a heavy thing out of a chest asks about removing it
--@include mgroom
--@include m8b
give("90 uncursed rocks");des.object({ id = "chest", x = 11, y = 5, locked = false, trapped = false, contents = function() des.object("plate mail"); end });
