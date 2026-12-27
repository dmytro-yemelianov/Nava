-- p1-pile-1: pile_limit 1 always skips, also a single thing
--@include mgroom
--@include m8b
at("uncursed apple", 1); ter("{", 2); at("uncursed orange", 2); at("uncursed pear", 2);
maketrap = 1; at("uncursed banana", 3);
des.trap({ type="arrow", x=u.ux+3, y=u.uy, seen=true });
