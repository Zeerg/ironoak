
var x = from a in source select a.B() ? c : c * 2;

var x = from a in source select somevar = a;

var x = from a in source select new { Name = a.B };

var x = from a in source
  where a.B == "A"
  select new { Name = a.B };

var x = from a in source
  orderby a.A descending
  orderby a.C ascending
  orderby 1
  select a;

var x = from a in source
  let z = new { a.A, a.B }
  select z;

var x = from a in sourceA
  join b in sourceB on a.FK equals b.PK
  select new { A.A, B.B };

var x = from a in sourceA
  from b in sourceB
  where a.FK == b.FK
  select new { A.A, B.B };

var x = from a in sourceA
  group a by a.Country into g
  select new { Country = g.Key, Population = g.Sum(p => p.Population) };


