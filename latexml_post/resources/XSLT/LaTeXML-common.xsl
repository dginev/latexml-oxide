<?xml version="1.0" encoding="utf-8"?>
<!--
/=====================================================================\
|  Common utility functions for stylesheet; for inclusion             |
|=====================================================================|
| Part of LaTeXML:                                                    |
|  Public domain software, produced as part of work done by the       |
|  United States Government & not subject to copyright in the US.     |
|=====================================================================|
| Bruce Miller <bruce.miller@nist.gov>                        #_#     |
| http://dlmf.nist.gov/LaTeXML/                              (o o)    |
\=========================================================ooo==U==ooo=/
-->
<xsl:stylesheet
    version     = "1.0"
    xmlns:xsl   = "http://www.w3.org/1999/XSL/Transform"
    xmlns:ltx   = "http://dlmf.nist.gov/LaTeXML"
    xmlns:exsl  = "http://exslt.org/common"
    xmlns:string= "http://exslt.org/strings"
    xmlns:date  = "http://exslt.org/dates-and-times"
    xmlns:func  = "http://exslt.org/functions"
    xmlns:f     = "http://dlmf.nist.gov/LaTeXML/functions"
    xmlns:aria  = "http://www.w3.org/ns/wai-aria"
    xmlns:data  = "http://dlmf.nist.gov/LaTeXML/data"
    xmlns:xhtml = "http://www.w3.org/1999/xhtml"
    extension-element-prefixes="func f exsl string date"
    exclude-result-prefixes = "ltx f func string data">

  <!-- ALL CAPS parameters are intended to be passed in;
       lower case ones are (mostly) intended for internal use-->

  <!-- ======================================================================
       Parameters -->
  <!-- The version of LaTeXML being used; for generator messages. -->
  <xsl:param name="LATEXML_VERSION"></xsl:param>

  <!-- A string indicating the date and time of document generation or processing. -->
  <xsl:param name="TIMESTAMP"></xsl:param>

  <!-- What version of RDFa to generate. [Set to "1.0" for broken behaviour] -->
  <xsl:param name="RDFA_VERSION"></xsl:param>

  <!-- Whether to use Namespaces in the generated xml/xhtml/...-->
  <xsl:param name="USE_NAMESPACES">true</xsl:param>

  <!-- Whether to use HTML5 constructs in the generated html. -->
  <xsl:param name="USE_HTML5"></xsl:param>

  <!-- The XHTML namespace -->
  <xsl:param name="XHTML_NAMESPACE">http://www.w3.org/1999/xhtml</xsl:param>

  <!-- Whether to use xml:id instead of plain ole id;
       Not sure if we ever should; probably depends on embedded schema, as well? -->
  <xsl:param name="USE_XMLID"></xsl:param>

  <!-- The namespace to use on html elements (typically XHTML_NAMESPACE or none) -->
  <xsl:param name="html_ns">
    <xsl:value-of select="f:if($USE_NAMESPACES,$XHTML_NAMESPACE,'')"/>
  </xsl:param>

  <!-- Whether to convert foreign-namespaced attributes into html-style data-* attributes -->
  <xsl:param name="USE_DATA_ATTRIBUTES">
    <xsl:value-of select="$USE_HTML5"/>
  </xsl:param>

  <!-- ======================================================================
       LaTeXML Identification
       (Maybe bring the Logo back?)
  -->
  <xsl:template name="LaTeXML_identifier">
    <xsl:if test="$LATEXML_VERSION or $TIMESTAMP">
      <xsl:comment>
        <xsl:text>Generated</xsl:text>
        <xsl:if test="$TIMESTAMP">
          <xsl:text> on </xsl:text>
          <xsl:value-of select="$TIMESTAMP"/>
        </xsl:if>
        <xsl:text> by LaTeXML oxide</xsl:text>
        <xsl:if test="$LATEXML_VERSION">
          <xsl:text> (version </xsl:text>
          <xsl:value-of select="$LATEXML_VERSION"/>
          <xsl:text>)</xsl:text>
        </xsl:if>
        <xsl:text> http://dlmf.nist.gov/LaTeXML/.</xsl:text>
      </xsl:comment>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:if>
    <xsl:if test="//ltx:date[@role='creation' or @role='conversion'][1]">
      <xsl:comment>
        <xsl:text>Document created on </xsl:text>
        <xsl:value-of select="translate(f:plain-text(//ltx:date/node()),'-','‐')"/>
        <xsl:text>.</xsl:text>
      </xsl:comment>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:if>
  </xsl:template>

  <!-- ======================================================================
       Customization Hooks (for redefinition)
       These are called in each (non-trivial) template within the main result element,
       before and after the content is processed.
       They are sorta "inner" begin & end.
       "Outer" begin & end is easy to do using <xsl:apply-imports/>
  -->
  <xsl:template match="*|/" mode="begin"/>
  <xsl:template match="*|/" mode="end"/>

  <!-- ======================================================================
       Utility functions
  -->
  <!-- Three-way if as function: f:if(test,iftrue,iffalse)
       Returns either the iftrue or iffalse branch, depending on test. -->
  <func:function name="f:if">
    <xsl:param name="test"/>
    <xsl:param name="iftrue"/>
    <xsl:param name="iffalse"/>
    <xsl:choose>
      <xsl:when test="$test"><func:result><xsl:value-of select="$iftrue"/></func:result></xsl:when>
      <xsl:otherwise><func:result><xsl:value-of select="$iffalse"/></func:result></xsl:otherwise>
    </xsl:choose>
  </func:function>

  <func:function name="f:min">
    <xsl:param name="a"/>
    <xsl:param name="b"/>
    <xsl:choose>
      <xsl:when test="$a &lt; $b"><func:result><xsl:value-of select="$a"/></func:result></xsl:when>
      <xsl:otherwise><func:result><xsl:value-of select="$b"/></func:result></xsl:otherwise>
    </xsl:choose>
  </func:function>

  <func:function name="f:max">
    <xsl:param name="a"/>
    <xsl:param name="b"/>
    <xsl:choose>
      <xsl:when test="$a > $b"><func:result><xsl:value-of select="$a"/></func:result></xsl:when>
      <xsl:otherwise><func:result><xsl:value-of select="$b"/></func:result></xsl:otherwise>
    </xsl:choose>
  </func:function>

  <func:function name="f:ends-with">
    <xsl:param name="string"/>
    <xsl:param name="ending"/>
    <func:result>
      <xsl:value-of select="substring($string,string-length($string) - string-length($ending)+1)
                            = $ending"/>
    </func:result>
  </func:function>

  <!-- Process a url
       HOOK: This is provided as a hook for any rewriting (eg. relativizing)
       you may want to do with href values.
  -->
  <func:function name="f:url">
    <xsl:param name="url"/>
    <func:result><xsl:value-of select="$url"/></func:result>
  </func:function>

  <!-- The string value of $node as plain text (a note's mark from its tag, an address), for every place that takes the
       text of an element that may hold a formula: without the U+2060 of an absent operand's MathML slot (latexml-oxide
       OXIDIZED_DESIGN_DIVERGENCES #1150, issue 991), there for the renderer's spacing (2509.25166's footnote marks). -->
  <func:function name="f:plain-text">
    <xsl:param name="node"/>
    <func:result select="translate(string($node),'&#x2060;','')"/>
  </func:function>

  <func:function name="f:class-pref">
    <xsl:param name="prefix"/>
    <xsl:param name="string"/>
    <func:result>
      <xsl:value-of select="f:class-pref-aux($prefix,normalize-space($string))"/>
    </func:result>
  </func:function>

  <func:function name="f:class-pref-aux">
    <xsl:param name="prefix"/>
    <xsl:param name="string"/>
    <func:result>
      <xsl:choose>
        <xsl:when test="$string = ''"></xsl:when>
        <xsl:when test="contains($string,' ')">
          <xsl:value-of select="concat($prefix,substring-before($string,' '),
                                ' ',f:class-pref-aux($prefix,substring-after($string,' ')))"/>
        </xsl:when>
        <xsl:otherwise>
          <xsl:value-of select="concat($prefix,$string)"/>
        </xsl:otherwise>
      </xsl:choose>
    </func:result>
  </func:function>

  <!-- (latexml-oxide) The tokens of $tokens (single spaces between) that $have lacks, a space before each. -->
  <func:function name="f:new-tokens">
    <xsl:param name="tokens"/>
    <xsl:param name="have"/>
    <xsl:variable name="token" select="substring-before(concat($tokens,' '),' ')"/>
    <xsl:variable name="rest" select="substring-after($tokens,' ')"/>
    <!-- (a tab or newline between $have's tokens, kept by a character reference, separates them as a space does) -->
    <xsl:variable name="kept"
                  select="f:if($token = '' or contains(concat(' ',translate($have,'&#x9;&#xA;&#xD;','   '),' '),concat(' ',$token,' ')),'',concat(' ',$token))"/>
    <xsl:choose>
      <xsl:when test="$rest = ''"><func:result select="$kept"/></xsl:when>
      <xsl:otherwise><func:result select="concat($kept,f:new-tokens($rest,$have))"/></xsl:otherwise>
    </xsl:choose>
  </func:function>

  <!-- (latexml-oxide) The links that are a contact's own: not those of a note inside it (the note's text is not the
       contact's address), so such a contact still gets its link. -->
  <func:function name="f:contact-refs">
    <xsl:param name="contact"/>
    <func:result select="$contact//ltx:ref[ancestor::*[self::ltx:note or self::ltx:contact][1][self::ltx:contact]]"/>
  </func:function>

  <func:function name="f:subst">
    <xsl:param name="string"/>
    <xsl:param name="pattern"/>
    <xsl:param name="replacement"/>
    <xsl:choose>
      <xsl:when test="contains($string,$pattern)">
        <func:result><xsl:value-of
        select="concat(substring-before($string,$pattern),
                       $replacement,
                       f:subst(substring-after($string,$pattern),$pattern,$replacement))"/>
        </func:result>
      </xsl:when>
      <xsl:otherwise>
        <func:result><xsl:value-of select="$string"/></func:result>
      </xsl:otherwise>
    </xsl:choose>
  </func:function>

  <!-- ======================================================================
       CONTEXT
       Note that LaTeXML's schema (modeled after latex) is more permissive about
       'miscellaneous' elements (such as tables, inline-blocks, etc) within
       inline context than HTML/HTML5. More than a validity problem, HTML5 parsers
       will rewrite the DOM to suit itself, resulting in flawed display.
       Virtually all LaTeXML templates take a 'context' parameter that should be either
       'inline' or (currently) anything else. Templates that generate elements
       that only accept inline markup should pass $context 'inline' to templates
       called or applied within.  Any block level templates (that expect to be
       used in such a context) should accomodate by using
       f:blockelement($context,'element')
       where 'element' is the html element they would normally generate.
       If this is used in an inline context, 'span' will be used instead,
       maintaining validity and avoiding DOM rewrites.
       Presumably there will be an appropriate class ltx_XXX css on the element
       which will set the display property appropriately.
  -->
  <func:function name="f:blockelement">
    <xsl:param name="context"/>
    <xsl:param name="blocktag"/>
    <xsl:choose>
      <xsl:when test="$context = 'inline'">
        <func:result>span</func:result>
      </xsl:when>
      <xsl:otherwise>
        <func:result><xsl:value-of select="$blocktag"/></func:result>
      </xsl:otherwise>
    </xsl:choose>
  </func:function>

  <!-- HTML allows a table in a div, not in a p or a span (OXIDIZED_DESIGN_DIVERGENCES #1568; LaTeXML-structure-xhtml.xsl
       writes the div). f:holds-table: true where only elements that may stand in a div are between the node and a table in it,
       not a heading, a link, an \emph or a note (a function call is dear: test descendant::ltx:tabular first). -->
  <func:function name="f:holds-table">
    <xsl:param name="node"/>
    <func:result select="boolean($node/self::ltx:tabular
      or $node[self::ltx:p or self::ltx:text or self::ltx:inline-block or self::ltx:inline-logical-block
               or self::ltx:inline-sectional-block or self::ltx:para or self::ltx:block or self::ltx:logical-block
               or self::ltx:quote or self::ltx:itemize or self::ltx:enumerate or self::ltx:description or self::ltx:item
               or self::ltx:theorem or self::ltx:proof or self::ltx:listing or self::ltx:listingline
               or self::ltx:equation or self::ltx:equationgroup
               or self::ltx:section or self::ltx:subsection or self::ltx:subsubsection
               or self::ltx:paragraph or self::ltx:subparagraph
               or self::ltx:table or self::ltx:figure or self::ltx:float]
              [ltx:tabular or *[descendant::ltx:tabular][f:holds-table(.)]])"/>
  </func:function>

  <!-- ======================================================================
       Dimension utilities
       [hopefully only see units of px or pt?
  -->

  <func:function name="f:dimunit">
    <xsl:param name="value"/>
    <func:result>
      <xsl:choose>
        <xsl:when test="contains($value,'px')">px</xsl:when>
        <xsl:when test="contains($value,'pt')">pt</xsl:when>
        <xsl:otherwise></xsl:otherwise>
      </xsl:choose>
    </func:result>
  </func:function>

  <func:function name="f:dimvalue">
    <xsl:param name="value"/>
    <xsl:variable name="unit"><xsl:value-of select="f:dimunit($value)"/></xsl:variable>
    <func:result>
      <xsl:value-of select="number(substring-before($value,$unit))"/>
    </func:result>
  </func:function>

  <func:function name="f:adddim">
    <xsl:param name="value1"/>
    <xsl:param name="value2"/>
    <xsl:variable name="unit1"><xsl:value-of select="f:dimunit($value1)"/></xsl:variable>
    <xsl:variable name="unit2"><xsl:value-of select="f:dimunit($value2)"/></xsl:variable>
    <func:result>
      <xsl:choose>
        <xsl:when test="$unit1 = $unit2">
          <xsl:value-of select="concat(f:dimvalue($value1)+f:dimvalue($value2),$unit1)"/>
        </xsl:when>
        <xsl:otherwise>
          <xsl:value-of select="concat(f:dimpx($value1)+f:dimpx($value2),'px')"/>
        </xsl:otherwise>
      </xsl:choose>
    </func:result>
  </func:function>

  <func:function name="f:half">
    <xsl:param name="value"/>
    <xsl:variable name="unit"><xsl:value-of select="f:dimunit($value)"/></xsl:variable>
    <func:result>
      <xsl:value-of select="concat(f:dimvalue($value) div 2,$unit)"/>
      </func:result>
  </func:function>

  <func:function name="f:dimpx">
    <xsl:param name="value"/>
    <func:result>
      <xsl:choose>
        <xsl:when test="contains($value,'px')">
          <xsl:value-of select="number(substring-before($value,'px'))"/>
        </xsl:when>
        <xsl:when test="contains($value,'pt')">
          <xsl:value-of select="number(substring-before($value,'pt'))*100 div 72"/>
        </xsl:when>
        <!-- other units? -->
        <xsl:otherwise>
          <xsl:value-of select="0"/>
        </xsl:otherwise>
      </xsl:choose>
    </func:result>
  </func:function>

  <func:function name="f:negate">
    <xsl:param name="value"/>
    <func:result>
      <xsl:choose>
        <xsl:when test="starts-with($value,'-')">
          <xsl:value-of select="substring-after($value,'-')"/>
        </xsl:when>
        <xsl:otherwise>
          <xsl:value-of select="concat('-',$value)"/>
        </xsl:otherwise>
      </xsl:choose>
    </func:result>
  </func:function>

  <!-- ======================================================================
       Utility Templates
  -->

  <!-- Add an attribute to the current node, but only if the value is non-empty -->
  <xsl:template name="add_attribute">
    <xsl:param name="name"/>
    <xsl:param name="value"/>
    <xsl:if test="not($value = '')">
      <xsl:attribute name="{$name}"><xsl:value-of select="$value"/></xsl:attribute>
    </xsl:if>
  </xsl:template>

  <xsl:template name="copy_foreign_attributes">
    <xsl:apply-templates select="@*[(namespace-uri() != '') and (namespace-uri() != 'http://www.w3.org/XML/1998/namespace')]" mode='copy-attribute'/>
  </xsl:template>

  <!-- This copies WHATEVER, in WHATEVER namespace.
       It's useful for MathML's annotation-xml, or SVG's foreignObject or similar.
       We use local-name() & namespace to try avoid namespace prefixes.
       But note that namespaced attributes WILL still be preserved.
       INCLUDING xml:id; not sure if html5 really accepts that,
       but it doesn't really accept arbitrary annotations, anyway.

       If copy-foreign templates hit latexml, svg or mathml,
       they'll resume with the normal templates.
  -->
  <xsl:template match="*" mode='copy-foreign'>
    <xsl:param name="context"/>
    <xsl:element name="{local-name()}" namespace="{namespace-uri()}">
      <xsl:for-each select="@*">
        <xsl:apply-templates select="." mode="copy-attribute"/>
      </xsl:for-each>
      <xsl:apply-templates mode='copy-foreign'>
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <!-- Assume we'll want to keep comments (may be important for script, eg)-->
  <xsl:template match="comment()" mode="copy-foreign">
    <xsl:comment><xsl:value-of select="."/></xsl:comment>
  </xsl:template>

  <!-- Assume that xhtml will be copied using same scheme as the generated html -->
  <xsl:template match="xhtml:*" mode='copy-foreign'>
    <xsl:element name="{local-name()}" namespace="{$html_ns}">
      <xsl:for-each select="@*">
        <xsl:apply-templates select="." mode="copy-attribute"/>
      </xsl:for-each>
      <xsl:apply-templates mode='copy-foreign'/>
    </xsl:element>
  </xsl:template>

  <!-- Embedded latexml, however, gets treated with the usual templates! -->
  <xsl:template match="ltx:*" mode='copy-foreign'>
    <xsl:param name="context"/>
    <xsl:apply-templates select="." >
      <xsl:with-param name="context"/>
    </xsl:apply-templates>
  </xsl:template>

  <!-- However, XMath elements appearing in an annotation (eg) should also be copied literally-->
  <xsl:template match="ltx:XMath | ltx:XMApp | ltx:XMTok | ltx:XMRef | ltx:XMHint
                       | ltx:XMArg | ltx:XMWrap | ltx:XMDual | ltx:XMText
                       | ltx:XMArray | ltx:XMRow | ltx:XMCell" mode='copy-foreign'>
    <xsl:element name="{local-name()}" namespace="{namespace-uri()}">
      <xsl:for-each select="@*">
        <xsl:apply-templates select="." mode="copy-attribute"/>
      </xsl:for-each>
      <xsl:apply-templates mode='copy-foreign'/>
    </xsl:element>
  </xsl:template>

  <!-- Tricky to set up templates for attributes with & without namespaces that override correctly -->

  <!-- Copy NON-namespaced attributes -->
  <xsl:template match="@*[namespace-uri() = '']" mode='copy-attribute'>
    <xsl:attribute name="{local-name()}" namespace="{namespace-uri()}">
      <xsl:value-of select="."/>
    </xsl:attribute>
  </xsl:template>

  <!-- Except those known to contain urls which may need relativizing...-->
  <xsl:template match="@href | @src | @action" mode='copy-attribute' priority='1'>
    <xsl:attribute name="{local-name()}">
      <xsl:value-of select="f:url(.)"/>
    </xsl:attribute>
  </xsl:template>

  <!-- Attributes in foreign namespaces are preserved or copied into data-XXX style attributes -->
  <xsl:template match="@*[(namespace-uri() != '') and (namespace-uri() != 'http://www.w3.org/XML/1998/namespace')]" mode='copy-attribute'>
    <xsl:variable name="prefix"><xsl:value-of select="substring-before(name(),':')"/></xsl:variable>
    <xsl:choose>
      <xsl:when test="$USE_HTML5='true' and $prefix = 'aria'">
        <!-- ARIA attributes are copied along into the HTML5 convention -->
        <xsl:choose>
          <xsl:when test="local-name() = 'role'">
            <xsl:attribute name="role">
              <xsl:value-of select="."/>
            </xsl:attribute>
          </xsl:when>
          <xsl:otherwise>
            <xsl:attribute name="{concat('aria-',local-name())}">
              <xsl:value-of select="."/>
            </xsl:attribute>
          </xsl:otherwise>
        </xsl:choose>
      </xsl:when>
      <xsl:when test="$USE_DATA_ATTRIBUTES != 'true'">
        <!-- TRY to use the same namespace prefix -->
        <xsl:call-template name="add_namespace">
          <xsl:with-param name="prefix" select="$prefix"/>
          <xsl:with-param name="url" select="namespace-uri()"/>
        </xsl:call-template>
        <xsl:attribute name="{name()}" namespace="{namespace-uri()}">
          <xsl:value-of select="."/>
        </xsl:attribute>
      </xsl:when>
      <xsl:when test="$prefix = 'data'">
        <xsl:attribute name="{concat('data-',local-name())}">
          <xsl:value-of select="."/>
        </xsl:attribute>
      </xsl:when>
      <xsl:otherwise>
        <xsl:attribute name="{concat('data-',$prefix,'-',local-name())}">
          <xsl:value-of select="."/>
        </xsl:attribute>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <!-- A stand-in's twin, which post-processing put in @data:standin for the html5 sheets (latexml-oxide
       OXIDIZED_DESIGN_DIVERGENCES #1249): the same data-standin as above, matched by name, which no other attribute
       pays for. -->
  <xsl:template match="@data:standin" mode="copy-attribute" priority="2">
    <xsl:attribute name="data-standin"><xsl:value-of select="."/></xsl:attribute>
  </xsl:template>

  <!-- With the exception of xml:* attributes, which are generally dropped -->
  <xsl:template match="@xml:*" mode='copy-attribute'/>
  <!-- Except for xml:id and xml:lang; For some formats, the xml: prefix is omitted -->
  <xsl:template match="@xml:id" mode='copy-attribute'>
    <xsl:attribute name="{f:if($USE_XMLID,'xml:id','id')}">
      <xsl:value-of select="."/>
    </xsl:attribute>
  </xsl:template>

  <!-- and xml:lang, similarly -->
  <xsl:template match="@xml:lang" mode='copy-attribute'>
    <xsl:attribute name="{f:if($USE_XMLID,'xml:lang','lang')}">
      <xsl:value-of select="."/>
    </xsl:attribute>
  </xsl:template>

  <!-- ======================================================================
       Common Attribute procedures
  -->

  <!-- Copy ID info from latexml elements to generated element.
       Note that it would be tempting to include this in add_attributes (below),
       since they appear almost always together. But there are cases (eg. column splits)
       where the id should appear only once, and other attributes might be copied onto several.-->
  <xsl:template name="add_id">
    <xsl:if test="@fragid">
      <xsl:attribute name="id"><xsl:value-of select="@fragid"/></xsl:attribute>
    </xsl:if>
  </xsl:template>

  <!-- Add the various common attributes to the html element being generated
       according to the attributes of the context node.
       This is an entry point for extensibilty.
       Would be nice if we could make provision for "extra classes",
       then we could incorporate the class attribute, as well.
       -->
  <xsl:template name="add_attributes">
    <xsl:param name="extra_classes" select="''"/>
    <xsl:param name="extra_style" select="''"/>
    <xsl:call-template name="add_classes">
      <xsl:with-param name="extra_classes" select="string($extra_classes)"/>
    </xsl:call-template>
    <xsl:call-template name="add_style">
      <xsl:with-param name="extra_style" select="string($extra_style)"/>
    </xsl:call-template>
    <xsl:apply-templates select="." mode="add_RDFa"/>
    <xsl:if test="@xml:lang">
      <xsl:apply-templates select="@xml:lang" mode="copy-attribute"/>
    </xsl:if>
    <xsl:call-template name="copy_foreign_attributes"/>
  </xsl:template>

  <!-- Add a class attribute value to the current html element
       according to the attributes of the context element:
       * the element name (this should be prefixed somehow!!!)
       * the class attribute
       * attributes in the Fontable.attribute set
       * content passed in via the parameter $extra_classes.

       HOOKS:
       (1) override by defining a more specific template with mode="classes"
       that applies templates with mode="base-classes".
       [ <xsl:apply-imports/> would be more elegant, but Xalan apparently doesn't
       see an IMPORTED template that calls <xsl:apply-imports/> ???]
       (2) pass in parameter $extra_classes
  -->
  <xsl:template name="add_classes">
    <xsl:param name="extra_classes" select="''"/>
    <xsl:call-template name="add_attribute">
      <xsl:with-param name="name" select="'class'"/>
      <xsl:with-param name="value">
        <xsl:apply-templates select="." mode="classes"/>
        <xsl:if test="$extra_classes and ($extra_classes != '')">
          <xsl:text> </xsl:text>
          <xsl:value-of select="$extra_classes"/>
        </xsl:if>
      </xsl:with-param>
    </xsl:call-template>
  </xsl:template>

  <xsl:template match="*" mode="classes">
    <xsl:apply-templates select="." mode="base-classes"/>
  </xsl:template>

  <!-- (latexml-oxide) a break's own class already names it (the engine writes ltx_break; astro-ph/0106027), and a
       break has no attribute that makes a class: its ltx_break once, then the rest of its class. -->
  <xsl:template match="ltx:break[@class]" mode="classes">
    <xsl:value-of select="concat('ltx_break',f:new-tokens(normalize-space(@class),'ltx_break'))"/>
  </xsl:template>

  <xsl:template match="*" mode="base-classes">
    <xsl:value-of select="concat('ltx_',local-name(.))"/>
    <!-- (latexml-oxide) a class names each token once (Perl repeats them): the element's own class may hold the
         token of its font (IEEEtran's bold biography name) or of its alignment (\centerline in {center},
         math/0510448, 2309.00005); ltx:break's own template drops the ltx_break of its class. -->
    <xsl:if test="@class">
      <xsl:value-of select="concat(' ',@class)"/> <!--Whatever strings that were given! -->
    </xsl:if>
    <xsl:if test="@font">
      <xsl:choose>
        <xsl:when test="contains(@class,'ltx_font_')">
          <xsl:value-of select="f:new-tokens(f:class-pref('ltx_font_',@font),@class)"/>
        </xsl:when>
        <xsl:otherwise>
          <xsl:value-of select="concat(' ',f:class-pref('ltx_font_',@font))"/>
        </xsl:otherwise>
      </xsl:choose>
    </xsl:if>
    <xsl:if test="@role">
      <xsl:value-of select="concat(' ',f:class-pref('ltx_role_',@role))"/>
    </xsl:if>
    <xsl:if test="@lists">
      <xsl:value-of select="concat(' ',f:class-pref('ltx_list_',@lists))"/>
    </xsl:if>
    <xsl:if test="@align">
      <xsl:choose>
        <xsl:when test="contains(@class,'ltx_align_')">
          <xsl:value-of select="f:new-tokens(f:class-pref('ltx_align_',@align),@class)"/>
        </xsl:when>
        <xsl:otherwise>
          <xsl:value-of select="concat(' ',f:class-pref('ltx_align_',@align))"/>
        </xsl:otherwise>
      </xsl:choose>
    </xsl:if>
    <xsl:if test="@vattach">
      <xsl:choose>
        <xsl:when test="contains(@class,'ltx_align_')">
          <xsl:value-of select="f:new-tokens(f:class-pref('ltx_align_',@vattach),@class)"/>
        </xsl:when>
        <xsl:otherwise>
          <xsl:value-of select="concat(' ',f:class-pref('ltx_align_',@vattach))"/>
        </xsl:otherwise>
      </xsl:choose>
    </xsl:if>
    <xsl:if test="@float">
      <xsl:value-of select="concat(' ',f:class-pref('ltx_align_float',@float))"/>
    </xsl:if>
    <xsl:if test="@framed">
      <xsl:value-of select="concat(' ','ltx_framed ',f:class-pref('ltx_framed_',@framed))"/>
    </xsl:if>
  </xsl:template>

  <!-- Add a CSS style attribute to the current html element
       according to attributes of the context node.
       * Positionable.attributes
       * Colorable.attributes

       Note that width & height (& padding versions)
       will be ignored in most cases... silly CSS.
       Note that some attributes clash because they're setting
       the same CSS property; there's no combining here (yet?).

       HOOKS:
       (1) override by defining a more specific template with mode="classes"
       that applies templates with mode="base-styling".
       (2) pass in parameter $extra_style
  -->
  <xsl:template name="add_style">
    <xsl:param name="extra_style" select="''"/>
    <xsl:call-template name="add_attribute">
      <xsl:with-param name="name" select="'style'"/>
      <xsl:with-param name="value">
        <xsl:apply-templates select="." mode="styling"/>
        <xsl:if test="$extra_style">
          <xsl:value-of select="$extra_style"/>
        </xsl:if>
      </xsl:with-param>
    </xsl:call-template>
  </xsl:template>

  <xsl:template match="*" mode="styling">
    <xsl:apply-templates select="." mode="base-styling"/>
  </xsl:template>

  <!-- (latexml-oxide) an \hbox never breaks its line: one set 0pt wide (\llap, \rlap, \makebox[0pt], \hbox to0pt)
       says nowrap, and so does each paragraph in it, whose class both stylesheets set normal; a box in it that TeX set
       at a measure (\parbox, minipage, p{}) breaks its lines there. Inline, so that it holds under every stylesheet
       (0705.0608, 1705.10408 and 1807.01378's dotted {BMAT} lines; 2011.08062's Fig. 3). -->
  <xsl:variable name="ZERO_WIDTH_BOXES" select="boolean(//*[@width='0.0pt'])"/>

  <xsl:template match="ltx:inline-block[@width='0.0pt'][not(@vattach)]
                       | ltx:p[@width='0.0pt'][not(@vattach)]" mode="styling">
    <xsl:apply-templates select="." mode="base-styling"/>
    <xsl:call-template name="add_white_space">
      <xsl:with-param name="value" select="'nowrap'"/>
    </xsl:call-template>
  </xsl:template>

  <!-- (the test is in the template: in the pattern, libxslt counts the text's siblings again for each of a line of
       thousands of pictures that hold text, math0701084) -->
  <xsl:template match="ltx:text" mode="styling">
    <xsl:apply-templates select="." mode="base-styling"/>
    <xsl:if test="@width='0.0pt'">
      <xsl:call-template name="add_white_space">
        <xsl:with-param name="value" select="'nowrap'"/>
      </xsl:call-template>
    </xsl:if>
  </xsl:template>

  <xsl:template match="ltx:*[@width][@vattach] | ltx:td[@width]" mode="styling">
    <xsl:apply-templates select="." mode="base-styling"/>
    <xsl:if test="$ZERO_WIDTH_BOXES and ancestor::*[@width='0.0pt']">
      <xsl:call-template name="add_white_space">
        <xsl:with-param name="value" select="'normal'"/>
      </xsl:call-template>
    </xsl:if>
  </xsl:template>

  <!-- (the nearest box around it that says how wide its lines are is 0pt wide; a note's lines are its own) -->
  <xsl:template match="ltx:p[not(@width)]" mode="styling">
    <xsl:apply-templates select="." mode="base-styling"/>
    <xsl:if test="$ZERO_WIDTH_BOXES and ancestor::*[@width='0.0pt' or self::ltx:note or (@width and not(self::ltx:text))][1]
                                        [@width='0.0pt'][not(@vattach)]">
      <xsl:call-template name="add_white_space">
        <xsl:with-param name="value" select="'nowrap'"/>
      </xsl:call-template>
    </xsl:if>
  </xsl:template>

  <xsl:template name="add_white_space">
    <xsl:param name="value"/>
    <xsl:if test="not(contains(@cssstyle,'white-space:'))">
      <xsl:value-of select="concat('white-space:',$value,';')"/>
    </xsl:if>
  </xsl:template>

  <xsl:template match="*" mode="base-styling">
    <xsl:if test="@fontsize">
      <xsl:value-of select="concat('font-size:',@fontsize,';')"/>
      <!-- (latexml-oxide) a relative size N% is also the CSS custom property ltx-font-scale, N/100, so a stylesheet
           can floor a tiny size that the percent alone compounds unreadably (OXIDIZED_DESIGN_DIVERGENCES #1333;
           ar5iv issues 163, 268; 2203.07814's listings, 1611.02036's \tiny tables); only a numeric percent with no
           space, written as the number in its shortest decimal form (format-number: libxml2's own conversion of
           8.2 is 8.199999999999999). -->
      <xsl:variable name="percent" select="substring-before(@fontsize,'%')"/>
      <xsl:if test="substring-after(@fontsize,'%') = '' and number($percent) = number($percent)
                    and translate($percent,' ','') = $percent">
        <xsl:value-of select="concat('--ltx-font-scale:',format-number(number($percent) div 100,'0.##########'),';')"/>
      </xsl:if>
    </xsl:if>
    <!-- (latexml-oxide) a LaTeXML box's width, height and depth are the CSS custom properties ltx-box-width,
         ltx-box-height and ltx-box-depth, TeX's own values, from which LaTeXML.css derives width, height and
         vertical-align (OXIDIZED_DESIGN_DIVERGENCES #1045); a rule's size is its ink, as an image's, and MathML's
         mspace/mpadded sizes are MathML's own. (The test is spelled where a size is, not in a variable every
         element of the page would compute.) -->
    <xsl:if test="@width">
      <xsl:value-of select="concat(f:if(self::ltx:* and not(self::ltx:rule),'--ltx-box-width:','width:'),@width,';')"/>
    </xsl:if>
    <xsl:if test="@height" >
      <xsl:choose>
        <xsl:when test="self::ltx:* and not(self::ltx:rule)">
          <xsl:value-of select="concat('--ltx-box-height:',@height,';')"/>
        </xsl:when>
        <xsl:when test="@depth">
          <xsl:value-of select="concat('height:',f:adddim(@height,@depth),';')"/>
        </xsl:when>
        <xsl:otherwise>
          <xsl:value-of select="concat('height:',@height,';')"/>
        </xsl:otherwise>
      </xsl:choose>
    </xsl:if>
    <xsl:if test="@depth">
      <xsl:choose>
        <xsl:when test="self::ltx:* and not(self::ltx:rule)">
          <xsl:value-of select="concat('--ltx-box-depth:',@depth,';')"/>
        </xsl:when>
        <xsl:when test="not(@yoffset)">
          <xsl:value-of select="concat('vertical-align:',f:negate(@depth),';')"/>
        </xsl:when>
      </xsl:choose>
    </xsl:if>
    <xsl:if test="@xoffset">
      <xsl:value-of select="concat('position:relative; left:',@xoffset,';')"/>
    </xsl:if>
    <xsl:if test="@yoffset">
      <xsl:choose>
        <!-- A box given its height or depth (\raisebox{y}[h][d]), and an overlay shifted sideways too (\lx@tweaked):
             the content is shifted without the line growing. -->
        <xsl:when test="@height or @depth or @xoffset">
          <xsl:value-of select="concat('position:relative; bottom:',@yoffset,';')"/>
        </xsl:when>
        <!-- TeX's \raise: the box moves and the line grows to hold it. -->
        <xsl:otherwise>
          <xsl:value-of select="concat('vertical-align:',@yoffset,';')"/>
        </xsl:otherwise>
      </xsl:choose>
    </xsl:if>
    <xsl:if test="@color">
      <xsl:value-of select="concat('--ltx-fg-color:',@color,';')"/>
    </xsl:if>
    <xsl:if test="@mathcolor">
      <xsl:value-of select="concat('--ltx-fg-color:',@mathcolor,';')"/>
    </xsl:if>
    <xsl:if test="@backgroundcolor">
      <xsl:value-of select="concat('--ltx-bg-color:',@backgroundcolor,';')"/>
    </xsl:if>
    <xsl:if test="@mathbackground">
      <xsl:value-of select="concat('--ltx-bg-color:',@mathbackground,';')"/>
    </xsl:if>
    <xsl:if test="@opacity"><xsl:value-of select="concat('opacity:',@opacity,';')"/></xsl:if>
    <xsl:if test="@framecolor">
      <xsl:value-of select="concat('--ltx-border-color:',@framecolor,';')"/>
    </xsl:if>
    <!-- (latexml-oxide) a float's panel grid (OXIDIZED_DESIGN_DIVERGENCES #887): its columns, its line as a fraction
         of the running-text column, that column in em where the page is TeX's and its widest row's fill, for the CSS of the flex rows and
         cells inside it, which inherit them; and a sized thing's width as a fraction of its line box (#1190), which a
         panel's flex cell states too (LaTeXML-para-xhtml.xsl build_subfigure). Each only for a numeric value
         (number(x) = number(x) is false for NaN), written as the number, never the attribute's text. -->
    <xsl:if test="number(@panelcols) = number(@panelcols)">
      <xsl:value-of select="concat('--ltx-panel-cols:',number(@panelcols),';')"/>
    </xsl:if>
    <xsl:if test="number(@panelline) = number(@panelline)">
      <xsl:value-of select="concat('--ltx-panel-line:',number(@panelline),';')"/>
    </xsl:if>
    <xsl:if test="number(@panelcolumn) = number(@panelcolumn)">
      <xsl:value-of select="concat('--ltx-panel-column:',number(@panelcolumn),';')"/>
    </xsl:if>
    <xsl:if test="number(@panelwidth) = number(@panelwidth)">
      <xsl:value-of select="concat('--ltx-panel-width:',number(@panelwidth),';')"/>
    </xsl:if>
    <!-- (latexml-oxide) until the stylesheets read these fractions, a box that owns rows of images fills the line it nearly
         fills in print; its images shrink to 0.8 of their size at least, under a sheet's own `min-width` (ar5iv.css: 7rem to
         20rem); a sub-float's margins are what its row leaves (a browser's are 40px). -->
    <xsl:if test="number(@panelwidth) = number(@panelwidth)">
      <xsl:variable name="panelwidth" select="number(@panelwidth)"/>
      <xsl:choose>
        <xsl:when test="self::ltx:graphics">
          <xsl:for-each select="(parent::ltx:block | parent::ltx:inline-block
                                 | parent::*[contains(@class,'ltx_figure_panel')]/parent::*)
                                [@panelcols and contains(@width,'pt') and not(@framed)][last()]">
            <xsl:value-of select="concat('min-width:',format-number(0.8 * $panelwidth
                                         * number(substring-before(@width,'pt')),'0.#'),'pt;')"/>
          </xsl:for-each>
        </xsl:when>
        <xsl:when test="self::ltx:block or self::ltx:inline-block">
          <xsl:if test="@panelcols and contains(@width,'pt') and not(@framed) and $panelwidth &gt;= 0.8
                        and ltx:graphics[contains(@class,'ltx_figure_panel')]">
            <xsl:text>width:100%;</xsl:text>
          </xsl:if>
        </xsl:when>
        <xsl:when test="contains(@class,'ltx_figure_panel')
                        and (self::ltx:figure or self::ltx:table or self::ltx:float)">
          <xsl:for-each select="parent::*[@panelcols and contains(@width,'pt') and not(@framed)]
                                [ancestor::ltx:figure or ancestor::ltx:table or ancestor::ltx:float]">
            <xsl:variable name="gap" select="(0.95 - @panelfill) * number(substring-before(@width,'pt'))
                                             div (2 * @panelcols)"/>
            <xsl:value-of select="concat('margin-inline:',format-number(f:if($gap &gt; 0,$gap,0),'0.#'),'pt;')"/>
          </xsl:for-each>
        </xsl:when>
      </xsl:choose>
    </xsl:if>
    <xsl:if test="number(@panelfill) = number(@panelfill)">
      <xsl:value-of select="concat('--ltx-panel-fill:',number(@panelfill),';')"/>
    </xsl:if>
    <xsl:if test="@cssstyle"><xsl:value-of select="concat(@cssstyle,';')"/></xsl:if>
  </xsl:template>

  <xsl:template name="add_transformable_attributes">
    <xsl:call-template name="add_attribute">
      <xsl:with-param name="name" select="'style'"/>
      <xsl:with-param name="value">
        <xsl:if test="@innerwidth"  >
          <xsl:value-of select="concat('--ltx-box-width:',@innerwidth,';')"/>
        </xsl:if>
        <!-- apparently we shouldn't put the innerheigth & innerdepth into the style;
         seems to mess up the positioning? -->
        <xsl:text>transform:</xsl:text>
        <xsl:apply-templates select='.' mode="transformable-transform"/>
        <xsl:text>;</xsl:text>
      </xsl:with-param>
    </xsl:call-template>
  </xsl:template>

  <xsl:template match="*" mode="transformable-transform">
    <xsl:if test="@xtranslate | @ytranslate">
      <xsl:value-of select="concat('translate(',f:if(@xtranslate,@xtranslate,0),',',
                                                f:if(@ytranslate,@ytranslate,0),') ')"/>
    </xsl:if>
    <xsl:if test="@xscale | @yscale">
      <xsl:value-of select="concat('scale(',f:if(@xscale,@xscale,1),',',
                                            f:if(@yscale,@yscale,1),') ')"/>
    </xsl:if>
    <xsl:if test="@angle">
      <xsl:value-of select="concat('rotate(',f:negate(@angle),'deg) ')"/>
    </xsl:if>
  </xsl:template>

  <!-- Add an RDFa attributes from the context element to the current one.
       All of these attributes (except content) could be IRI (ie. URL),
       as well as term(s), CURIE, etc.  So, should f:url(.) be applied?
       It either needs to be written safely enough, or a safer version applied-->
  <xsl:template match="*" mode="add_RDFa">
    <!-- perhaps we want to disallow these being spread around?
    <xsl:if test="@vocab">
      <xsl:attribute name="vocab"><xsl:value-of select="@vocab"/></xsl:attribute>
    </xsl:if>
    <xsl:if test="@prefix">
      <xsl:attribute name="prefix"><xsl:value-of select="@prefix"/></xsl:attribute>
    </xsl:if>
    -->
    <xsl:if test="@about">
      <xsl:attribute name="about"><xsl:value-of select="@about"/></xsl:attribute>
    </xsl:if>
    <xsl:if test="@resource">
      <xsl:attribute name="resource"><xsl:value-of select="@resource"/></xsl:attribute>
    </xsl:if>
    <xsl:if test="@property">
      <xsl:attribute name="property"><xsl:value-of select="@property"/></xsl:attribute>
    </xsl:if>
    <xsl:if test="@rel">
      <xsl:attribute name="rel"><xsl:value-of select="@rel"/></xsl:attribute>
    </xsl:if>
    <xsl:if test="@rel">
      <xsl:attribute name="rel"><xsl:value-of select="@rel"/></xsl:attribute>
    </xsl:if>
    <xsl:if test="@rev">
      <xsl:attribute name="rev"><xsl:value-of select="@rev"/></xsl:attribute>
    </xsl:if>
    <xsl:if test="@typeof">
      <xsl:attribute name="typeof"><xsl:value-of select="@typeof"/></xsl:attribute>
    </xsl:if>
    <xsl:if test="@datatype">
      <xsl:attribute name="datatype"><xsl:value-of select="@datatype"/></xsl:attribute>
    </xsl:if>
    <xsl:if test="@content">
      <xsl:attribute name="content"><xsl:value-of select="@content"/></xsl:attribute>
    </xsl:if>
  </xsl:template>

  <xsl:template name="add_RDFa_prefix">
    <xsl:if test='/*/@prefix'>
      <xsl:attribute name='prefix'><xsl:value-of select='/*/@prefix'/></xsl:attribute>
      <xsl:if test="$RDFA_VERSION = '1.0'">
        <xsl:attribute name="version">XHTML+RDFa 1.0</xsl:attribute>
        <xsl:call-template name="add_RDFa1.0_namespaces">
          <xsl:with-param name="prefix" select="normalize-space(/*/@prefix)"/>
        </xsl:call-template>
      </xsl:if>
    </xsl:if>
  </xsl:template>

  <!-- This converts the RDFa 1.1 prefix attribute into RDFa 1.0 namespace declarations
       It "SHOULD NOT" be used -->
  <xsl:template name="add_RDFa1.0_namespaces">
    <xsl:param name="prefix"/>
    <xsl:if test="$prefix != ''">
      <!-- peal off 1st "prefix: url" pair, and add as namespace declaration. -->
      <xsl:call-template name="add_namespace">
        <xsl:with-param name="prefix" select="substring-before($prefix,':')"/>
        <xsl:with-param name="url">
          <xsl:choose>
            <xsl:when test="substring-before(substring-after($prefix,' '),' ')">
              <xsl:value-of select="substring-before(substring-after($prefix,' '),' ')"/>
            </xsl:when>
            <xsl:otherwise>
              <xsl:value-of select="substring-after($prefix,' ')"/>
            </xsl:otherwise>
          </xsl:choose>
        </xsl:with-param>
      </xsl:call-template>
      <!-- Recurse on any remaining pairs -->
      <xsl:call-template name="add_RDFa1.0_namespaces">
        <xsl:with-param name="prefix" select="substring-after(substring-after($prefix,' '),' ')"/>
      </xsl:call-template>
    </xsl:if>
  </xsl:template>

  <!-- obscure trickiness to add an xmlns:prefix=url without
       introducing the namespace xmlns, extra dummy qnames with prefix, and so on.-->
  <xsl:template name="add_namespace">
    <xsl:param name="prefix"/>
    <xsl:param name="url"/>
    <xsl:variable name="dummy">
      <dummy><xsl:attribute name="{concat($prefix,':dummy')}" namespace="{$url}"/></dummy>
    </xsl:variable>
    <xsl:copy-of select="exsl:node-set($dummy)/*/namespace::*"/>
  </xsl:template>

  <!-- Add a data scheme url attribute (typically href) containing the data
       stored in @data, according to @datatype and @dataencoding -->
  <xsl:template name="add_data_attribute">
    <xsl:param name="name"/>
    <xsl:attribute name="{$name}">
      <xsl:value-of select="concat('data:',
                            f:if(@datamimetype,@datamimetype,'text/plain'),
                            f:if(@dataencoding, concat(';',@dataencoding),''),
                            ',',@data)"/>
    </xsl:attribute>
  </xsl:template>
</xsl:stylesheet>
