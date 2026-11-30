// The binding for insertxml_block_at_a_text_point_warns.tex: an inline chunk, a block chunk, a para chunk.
DefConstructor("\\ixi", |document| { document.insertXML("<text xmlns=\"http://dlmf.nist.gov/LaTeXML\">ii</text>"); });
DefConstructor("\\ixb", |document| { document.insertXML("<p xmlns=\"http://dlmf.nist.gov/LaTeXML\">bb</p>"); });
DefConstructor("\\ixp", |document| { document.insertXML("<para xmlns=\"http://dlmf.nist.gov/LaTeXML\"><p>pp</p></para>"); });
