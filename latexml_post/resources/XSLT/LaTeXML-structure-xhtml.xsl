<?xml version="1.0" encoding="utf-8"?>
<!--
/=====================================================================\
|  LaTeXML-structure-xhtml.xsl                                        |
|  Converting documents structure to xhtml                            |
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
    xmlns:f     = "http://dlmf.nist.gov/LaTeXML/functions"
    xmlns:func  = "http://exslt.org/functions"
    xmlns:exsl  = "http://exslt.org/common"
    extension-element-prefixes="f func exsl"
    exclude-result-prefixes = "ltx f func exsl">

  <!-- whether to split index lists into two columns -->
  <xsl:param name="USE_TWOCOLUMN_INDEX"></xsl:param>
  <!-- whether to split glossary lists into two columns -->
  <xsl:param name="USE_TWOCOLUMN_GLOSSARY"></xsl:param>

  <!-- ======================================================================
       Document Structure
       ====================================================================== -->

  <!-- We don't really anticipate document structure appearing in inline contexts,
       so we pretty much ignore the $context switches.
       However, a few elements like title do switch to inline.
       See the CONTEXT discussion in LaTeXML-common -->

  <xsl:strip-space elements="ltx:document ltx:part ltx:chapter ltx:section ltx:subsection
                             ltx:subsubsection ltx:paragraph ltx:subparagraph
                             ltx:bibliography ltx:appendix ltx:index ltx:glossary
                             ltx:slide ltx:sidebar"/>

  <xsl:template match="ltx:tag[@role]"/>

  <!-- Don't display tags; they're in the title -->
  <xsl:template match="ltx:document/ltx:tags | ltx:part/ltx:tags | ltx:chapter/ltx:tags
                       | ltx:section/ltx:tags | ltx:subsection/ltx:tags | ltx:subsubsection/ltx:tags
                       | ltx:paragraph/ltx:tags | ltx:subparagraph/ltx:tags
                       | ltx:bibliography/ltx:tags | ltx:appendix/ltx:tags | ltx:index/ltx:tags | ltx:glossary/ltx:tags
                       | ltx:sidebar/ltx:tags | ltx:slide/ltx:tags"/>

  <xsl:template match="ltx:document | ltx:part | ltx:chapter
                       | ltx:section | ltx:subsection | ltx:subsubsection
                       | ltx:paragraph | ltx:subparagraph
                       | ltx:bibliography | ltx:appendix | ltx:index | ltx:glossary
                       | ltx:slide">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="{f:if($USE_HTML5,f:if(local-name(.) = 'document','article','section'),'div')}"
                 namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:sectional-block">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="{f:blockelement($context,'div')}" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:inline-sectional-block">
    <xsl:param name="context"/>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <!-- The elements of inline content, where they hold a table. In block context they are a div, and a child on the way to
       the table keeps that context, so that the table is a real one, whose cells span; else they are what their own
       templates write (OXIDIZED_DESIGN_DIVERGENCES #1568). The sheets of those (inline, block, misc, para) are imported before
       this one, so it takes precedence: their other forms — the \phantom, the scaled box, and unframed row-owning
       @panelcols boxes (a div with its rows, `box_content` in LaTeXML-misc-xhtml.xsl) — are left out here. -->
  <xsl:template match="ltx:p[descendant::ltx:tabular]
                       | ltx:text[descendant::ltx:tabular][not(contains(@class,'ltx_phantom'))]
                       | ltx:inline-block[descendant::ltx:tabular][not(@angle | @xtranslate | @ytranslate | @xscale | @yscale)][not(@panelcols and not(@framed))]
                       | ltx:inline-logical-block[descendant::ltx:tabular]
                       | ltx:inline-sectional-block[descendant::ltx:tabular]">
    <xsl:param name="context"/>
    <xsl:variable name="holds" select="$context != 'inline' and f:holds-table(.)"/>
    <xsl:if test="self::ltx:p or self::ltx:inline-block"><xsl:text>&#x0A;</xsl:text></xsl:if>
    <xsl:variable name="tag">
      <xsl:choose>
        <xsl:when test="$holds">div</xsl:when>
        <xsl:when test="self::ltx:p and $context != 'inline'">p</xsl:when>
        <xsl:otherwise>span</xsl:otherwise>
      </xsl:choose>
    </xsl:variable>
    <xsl:element name="{$tag}" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes">
        <xsl:with-param name="extra_classes" select="f:if(self::ltx:text[@width],'ltx_inline-block','')"/>
      </xsl:call-template>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="'inline'"/>
      </xsl:apply-templates>
      <xsl:for-each select="node()">
        <xsl:choose>
          <xsl:when test="$holds and (self::ltx:tabular or descendant::ltx:tabular and f:holds-table(.))">
            <xsl:apply-templates select=".">
              <xsl:with-param name="context" select="$context"/>
            </xsl:apply-templates>
          </xsl:when>
          <xsl:otherwise>
            <xsl:apply-templates select=".">
              <xsl:with-param name="context" select="'inline'"/>
            </xsl:apply-templates>
          </xsl:otherwise>
        </xsl:choose>
      </xsl:for-each>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="'inline'"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <!-- same, but move author to end -->
  <xsl:template match="ltx:sidebar">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="{f:if($USE_HTML5,'article','div')}"
                 namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="*[not(./ltx:creator)]">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:call-template name="sidebarauthordate"/>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>


  <xsl:template match="ltx:abstract">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="div" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:if test="@name">
        <xsl:element name="h6" namespace="{$html_ns}">
          <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
          <xsl:attribute name="class">ltx_title ltx_title_abstract</xsl:attribute>
          <xsl:apply-templates select="@name">
            <xsl:with-param name="context" select="$innercontext"/>
          </xsl:apply-templates>
        </xsl:element>
      </xsl:if>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:acknowledgements">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="div" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:if test="@name">
        <xsl:text>&#x0A;</xsl:text>
        <xsl:element name="h6" namespace="{$html_ns}">
          <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
          <xsl:attribute name="class">ltx_title ltx_title_acknowledgements</xsl:attribute>
          <xsl:apply-templates select="@name">
            <xsl:with-param name="context" select="$innercontext"/>
          </xsl:apply-templates>
          <xsl:text>.</xsl:text>
        </xsl:element>
      </xsl:if>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <!-- The label of keywords or a classification: the name its class prints, else the scheme; and one space between it
       and the text, in the text itself, whatever space ends the name or begins the text (none after a dash,
       IEEEtran's "Index Terms—"). -->
  <xsl:template name="subject_label">
    <xsl:param name="class"/>
    <xsl:variable name="label">
      <xsl:call-template name="trim_end">
        <xsl:with-param name="text">
          <xsl:choose>
            <xsl:when test="normalize-space(translate(@name,'&#xA0;',' '))"><xsl:value-of select="@name"/></xsl:when>
            <xsl:otherwise><xsl:value-of select="@scheme"/></xsl:otherwise>
          </xsl:choose>
        </xsl:with-param>
      </xsl:call-template>
    </xsl:variable>
    <xsl:if test="string($label)">
      <xsl:text>&#x0A;</xsl:text>
      <xsl:element name="h6" namespace="{$html_ns}">
        <xsl:attribute name="class"><xsl:value-of select="$class"/></xsl:attribute>
        <xsl:value-of select="$label"/>
      </xsl:element>
      <!-- (a formula's own text may begin with a space that no one sees) -->
      <xsl:variable name="first" select="(.//text()[not(ancestor::ltx:Math)]|.//ltx:Math)[1]"/>
      <xsl:if test="node() and not(contains('-&#x2013;&#x2014;',substring($label,string-length($label))))
                    and not($first[self::text()][not(normalize-space(translate(substring(.,1,1),'&#xA0;',' ')))])">
        <xsl:text> </xsl:text>
      </xsl:if>
    </xsl:if>
  </xsl:template>

  <!-- $text without the spaces and no-break spaces at its end -->
  <xsl:template name="trim_end">
    <xsl:param name="text"/>
    <xsl:variable name="length" select="string-length($text)"/>
    <xsl:choose>
      <xsl:when test="$length and not(normalize-space(translate(substring($text,$length),'&#xA0;',' ')))">
        <xsl:call-template name="trim_end">
          <xsl:with-param name="text" select="substring($text,1,$length - 1)"/>
        </xsl:call-template>
      </xsl:when>
      <xsl:otherwise><xsl:value-of select="$text"/></xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <xsl:preserve-space elements="ltx:keywords"/>
  <xsl:template match="ltx:keywords">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="div" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:call-template name="subject_label">
        <xsl:with-param name="class" select="'ltx_title ltx_title_keywords'"/>
      </xsl:call-template>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <xsl:preserve-space elements="ltx:classification"/>
  <xsl:template match="ltx:classification">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="div" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:call-template name="subject_label">
        <xsl:with-param name="class" select="'ltx_title ltx_title_classification'"/>
      </xsl:call-template>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <!--  ======================================================================
       Titles.
       ====================================================================== -->
  <!-- Hack to determine the `levels' of various sectioning.
       Given that the nesting could consist of any of
       document/part/chapter/section or appendix/subsection/subsubsection
       /paragraph/subparagraph
       We'd like to assign h1,h2,... sensibly.
       Or should the DTD be more specific? -->

  <xsl:param name="title_level">6</xsl:param>

  <!-- Awkward bit of logic to determine the heading level for the title of a sectional unit.
       We may have a full book document starting with parts, chapters, etc, (so sections are lower)
       OR have a page pulled out, of a section (so the section is top-level IN THIS PAGE).
       Note that there may be subsections in a doc, but a particular paragraph's parent
       may be a section, not a subsection! We still want consistent layout & styling.
       Additional complication is that bibligraphy (etc) may be section or chapter level. -->

  <func:function name="f:section-head-level">
    <xsl:param name="node"/>
    <xsl:param name="value" select="f:section-level($node)"/>
    <func:result><xsl:value-of select="f:if($value > 6, 6, $value)"/></func:result>
  </func:function>

  <func:function name="f:section-level">
    <xsl:param name="node"/>
    <xsl:param name="name" select="local-name($node)"/>
    <xsl:param name="level" select="f:seclev-aux($name)"/>
    <func:result>
      <xsl:choose>
        <xsl:when test="$level > 0"><xsl:value-of select="$level"/></xsl:when>
        <!-- Fallback: If some ancestor has a title, we're 1 deeper than its level -->
        <xsl:when test="exsl:node-set($node)/ancestor::*[ltx:title]">
          <xsl:value-of select="1+f:section-level(exsl:node-set($node)/ancestor::*[ltx:title][1])"/>
        </xsl:when>
        <!-- Otherwise, whatever we are, we're the top level(?) -->
        <xsl:otherwise>1</xsl:otherwise>
      </xsl:choose>
    </func:result>
  </func:function>

  <!-- Attempt computing level based on "known" structural elements.
  Given the normal heirarchy: document > part > chapter > (sub) section > (sub) paragraph,
  the level of an element type is generally the level of it's parent-type
  plus 1 if the parent-type is actually present, with a title.
  Special considerations are needed to detect whether backmatter elements
  (appendix | index | glossary | bibliography) are appearing at the level of chapters or sections.

  PERF (latexml-oxide divergence): the level for a given element-type NAME is a
  document-GLOBAL constant — it depends only on which structural element types are
  present (the `boolean(//ltx:X/ltx:title)` probes below), NOT on the calling node.
  The upstream f:seclev-aux recomputed these whole-tree `//` descendant scans on
  EVERY heading (`f:section-head-level` fires per `ltx:title`), giving
  O(headings × tree-size) ≈ O(n²) — the dominant XSLT hotspot on large
  math/section-heavy docs (witness 2404.12418: XSLT 150s; gdb hot path
  `xsltValueOf → xmlXPathNextDescendant`). Precompute each level ONCE as a global
  variable; f:seclev-aux just selects the matching one. OUTPUT-NEUTRAL (identical
  values, evaluated once instead of per-heading). Candidate for upstreaming to
  Perl LaTeXML, which has the identical O(n²). See docs/performance/ARXIV_PERFORMANCE.md.
-->
  <xsl:variable name="seclev_document" select="1"/>
  <xsl:variable name="seclev_part"
                select="$seclev_document + number(boolean(//ltx:document))"/>
  <xsl:variable name="seclev_chapter"
                select="$seclev_part + number(boolean(//ltx:part/ltx:title))"/>
  <xsl:variable name="seclev_section"
                select="$seclev_chapter
                        + number(boolean(//ltx:chapter/ltx:title
                                         | //ltx:appendix/ltx:section/ltx:title))"/>
  <xsl:variable name="seclev_subsection"
                select="$seclev_section
                        + number(boolean(//ltx:section/ltx:title
                                         | //ltx:appendix/ltx:subsection/ltx:title))"/>
  <xsl:variable name="seclev_subsubsection"
                select="$seclev_subsection + number(boolean(//ltx:subsection/ltx:title))"/>
  <xsl:variable name="seclev_paragraph"
                select="$seclev_subsubsection + number(boolean(//ltx:subsubsection/ltx:title))"/>
  <xsl:variable name="seclev_subparagraph"
                select="$seclev_paragraph + number(boolean(//ltx:paragraph/ltx:title))"/>
  <!-- Backmatter (appendix|index|glossary|bibliography): chapter-level if there are
       chapters or sections-within-appendices, else section-level. -->
  <xsl:variable name="seclev_backmatter"
                select="f:if(//ltx:chapter | //ltx:appendix/ltx:section,
                             $seclev_chapter, $seclev_section)"/>

  <!-- Whether the document carries a navigation "up" ref (added by post-processing
       for split / multi-page output). This is document-global (//ltx:navigation
       resolves from the root regardless of context), so memoize it ONCE here rather
       than re-scanning the whole tree from inside every maketitle. Without this, a
       large book (hundreds of titled units) does O(titles × tree-size) descendant
       scans — the dominant XSLT cost on big documents (2605.01585: 22.7 s of 24.9 s).
       Output-neutral. -->
  <xsl:variable name="maketitle_has_up_nav"
                select="boolean(//ltx:navigation/ltx:ref[@rel='up'])"/>

  <func:function name="f:seclev-aux">
    <xsl:param name="name"/>
    <func:result>
      <xsl:choose>
        <xsl:when test="$name = 'document'"><xsl:value-of select="$seclev_document"/></xsl:when>
        <xsl:when test="$name = 'part'"><xsl:value-of select="$seclev_part"/></xsl:when>
        <xsl:when test="$name = 'chapter'"><xsl:value-of select="$seclev_chapter"/></xsl:when>
        <xsl:when test="$name = 'section'"><xsl:value-of select="$seclev_section"/></xsl:when>
        <xsl:when test="$name = 'subsection'"><xsl:value-of select="$seclev_subsection"/></xsl:when>
        <xsl:when test="$name = 'subsubsection'"><xsl:value-of select="$seclev_subsubsection"/></xsl:when>
        <xsl:when test="$name = 'paragraph'"><xsl:value-of select="$seclev_paragraph"/></xsl:when>
        <xsl:when test="$name = 'subparagraph'"><xsl:value-of select="$seclev_subparagraph"/></xsl:when>
        <!-- just put low-level structures, like proofs or theorems, at h6 -->
        <xsl:when test="$name = 'theorem' or $name = 'proof'">6</xsl:when> <!--what else?-->
        <xsl:when test="$name = 'appendix' or $name = 'index'
                        or $name = 'glossary' or $name = 'bibliography'">
          <xsl:value-of select="$seclev_backmatter"/>
        </xsl:when>
      </xsl:choose>
    </func:result>
  </func:function>

  <!-- Whether a titlepage stands for its sibling title (the `ltx:title` template below): one with ink, neither
       continuing the title block nor the text set before it. -->
  <func:function name="f:titlepage-stands">
    <xsl:param name="node"/>
    <func:result select="boolean(exsl:node-set($node)[not(contains(concat(' ',@class,' '),' ltx_titlepage_continued '))][not(contains(concat(' ',@class,' '),' ltx_titlepage_before '))][normalize-space(.) or descendant::*[local-name()='graphics' or local-name()='picture' or local-name()='Math' or local-name()='svg']])"/>
  </func:function>

  <xsl:preserve-space elements="ltx:title"/>
  <xsl:template match="ltx:title">
    <xsl:param name="context"/>
    <!-- Skip title, if the parent has a titlepage, or if writing a cv! -->
    <!-- Only a titlepage with ink stands for the title: an empty one (`\begin{titlepage}\vspace*{2cm}\end{titlepage}`
         before `\maketitle`) prints nothing, and the title stays (OXIDIZED_DESIGN #761); nor does one continuing the title
         block, the cover lines printed after the title and before a late abstract (`ltx_titlepage_continued`,
         OXIDIZED_DESIGN_DIVERGENCES #903), nor the body text set before `\maketitle` (`ltx_titlepage_before`, #262). -->
    <xsl:if test="not(parent::*/child::ltx:titlepage[f:titlepage-stands(.)])">
      <xsl:text>&#x0A;</xsl:text>
      <!-- In html5, could have wrapped in hgroup, but that was deprecated -->
      <xsl:call-template name="maketitle">
        <xsl:with-param name="context" select="$context"/>
      </xsl:call-template>
    </xsl:if>
  </xsl:template>

  <xsl:strip-space elements="ltx:titlepage"/>

  <xsl:template match="ltx:titlepage">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="div" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes">
      </xsl:call-template>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <!-- The title's pubnotes, which `maketitle` prints, go on the first cover standing for it (1311.0214's
           cernphprep `\Collaboration{…\thanks{…}}`); untitled, the creator/pubnote template prints them. -->
      <xsl:if test="../ltx:title and ../ltx:pubnote and f:titlepage-stands(.)
                    and not(preceding-sibling::ltx:titlepage[f:titlepage-stands(.)])">
        <xsl:text>&#x0A;</xsl:text>
        <xsl:call-template name="pubnotes">
          <xsl:with-param name="context" select="$context"/>
          <xsl:with-param name="extra_class" select="'ltx_pubnotes_meta'"/>
        </xsl:call-template>
      </xsl:if>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:title" mode="classes">
    <xsl:apply-templates select="." mode="base-classes"/>
    <xsl:text> </xsl:text>
    <xsl:value-of select="concat('ltx_title_',local-name(..))"/>
  </xsl:template>

  <!-- theorem & proof titles aren't quite the same as sectional ones...?
       However, need to define it here, so it's precedence against
       plain ole ltx:title can be better controlled-->
  <xsl:template match="ltx:theorem/ltx:title | ltx:proof/ltx:title">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="h6" namespace="{$html_ns}">
      <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <!-- Convert a title to an <h1>..<h6>, with appropriate classes and content.
       In html5, IFF section/article elements are used, we can (& should?) use only h1.
       The title chunk also contains authors, subtitles, etc. -->
    <!-- or maybe not? seems the w3c validator is recommending against using h1 everywhere
     name="{concat('h',f:section-head-level(parent::*))}"
     name="{f:if($USE_HTML5,'h1',concat('h',f:section-head-level(parent::*)))}" -->
  <xsl:template name="maketitle">
    <xsl:param name="context"/>
    <xsl:element name="{concat('h',f:section-head-level(parent::*))}" namespace="{$html_ns}">
      <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <!-- Only genuine title FOOTNOTES (\thanks, \titlenote/\subtitlenote →
           role note/thanks) belong INSIDE the <h1>. Publication METADATA
           (conference, DOI, ISBN, journal, volume, …) does not — nesting it in
           the title element leaks frontmatter into the title (a stray dagger on
           the heading + the metadata living in the <h1> DOM). See
           arXiv/html_feedback#6886; divergence from vanilla LaTeXML's
           "collect ALL pubnotes into the title" (OXIDIZED_DESIGN). -->
      <xsl:variable name="titlenotes"
                    select="parent::*/ltx:pubnote[@role='note' or @role='thanks']"/>
      <xsl:if test="$titlenotes">
      <xsl:call-template name="pubnotes">
        <xsl:with-param name="context" select="$innercontext"/>
        <xsl:with-param name="notes" select="$titlenotes"/>
      </xsl:call-template>
      </xsl:if>
    </xsl:element>
    <!-- Publication metadata pubnotes as a SIBLING block after the title. -->
    <xsl:variable name="metanotes"
                  select="parent::*/ltx:pubnote[not(@role='note' or @role='thanks')]"/>
    <xsl:if test="$metanotes">
      <xsl:text>&#x0A;</xsl:text>
      <xsl:call-template name="pubnotes">
        <xsl:with-param name="context" select="$context"/>
        <xsl:with-param name="notes" select="$metanotes"/>
        <xsl:with-param name="extra_class" select="'ltx_pubnotes_meta'"/>
      </xsl:call-template>
    </xsl:if>
    <!-- include parent's subtitle, author & date (if any)-->
    <xsl:apply-templates select="../ltx:subtitle" mode="intitle">
      <xsl:with-param name="context" select="$context"/>
    </xsl:apply-templates>
    <xsl:if test="not(parent::ltx:sidebar)">
      <xsl:call-template name="authors">
        <xsl:with-param name="context" select="$context"/>
      </xsl:call-template>
      <xsl:if test="parent::ltx:document or not($maketitle_has_up_nav)">
        <xsl:call-template name="dates">
          <xsl:with-param name="context" select="$context"/>
          <xsl:with-param name="dates" select="../ltx:date"/>
        </xsl:call-template>
      </xsl:if>
    </xsl:if>
    <xsl:apply-templates select="." mode="end">
      <xsl:with-param name="context" select="$context"/>
    </xsl:apply-templates>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:apply-templates select="parent::*" mode="auto-toc">
      <xsl:with-param name="context" select="$context"/>
    </xsl:apply-templates>
  </xsl:template>

  <xsl:template name="pubnotes">
    <xsl:param name="context"/>
    <!-- Which pubnotes to render (a node-set); default = all, for callers that
         do not split them. `extra_class` distinguishes the metadata block that
         maketitle now emits OUTSIDE the title from the in-title footnote block. -->
    <xsl:param name="notes" select="parent::*/ltx:pubnote"/>
    <xsl:param name="extra_class" select="''"/>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:attribute name="class">
        <xsl:text>ltx_pubnotes</xsl:text>
        <xsl:if test="$extra_class != ''">
          <xsl:value-of select="concat(' ',$extra_class)"/>
        </xsl:if>
      </xsl:attribute>
      <xsl:element name="span" namespace="{$html_ns}">
        <xsl:attribute name="class">ltx_pubnotes_content</xsl:attribute>
        <xsl:apply-templates select="$notes" mode="intitle">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
      </xsl:element>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:pubnote"/>
  <xsl:template match="ltx:pubnote" mode="intitle">
    <xsl:param name="context"/>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:if test="@name">
        <xsl:element name="span" namespace="{$html_ns}">
          <xsl:attribute name="class">ltx_note_name</xsl:attribute>
          <xsl:value-of select="@name"/>
        </xsl:element>
      </xsl:if>
      <xsl:apply-templates select="." mode="inner"/>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:pubnote" mode="inner">
    <xsl:param name="context"/>
    <xsl:apply-templates/>
  </xsl:template>

  <!-- A DOI given as text links it; one holding markup (pnas-new's `\doi{\url{…}}`) is rendered
       as any pubnote, not wrapped in a second anchor. -->
  <xsl:template match="ltx:pubnote[@role='doi'][not(*)]" mode="inner">
    <xsl:param name="context"/>
    <xsl:element name="a" namespace="{$html_ns}">
      <xsl:attribute name="href"><xsl:value-of select="concat('https://doi.org/',text())"/></xsl:attribute>
      <xsl:apply-templates/>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:pubnote[@role='arxiv']" mode="inner">
    <xsl:param name="context"/>
    <xsl:element name="a" namespace="{$html_ns}">
      <xsl:attribute name="href"><xsl:value-of select="concat('https://arxiv.org/abs/',text())"/></xsl:attribute>
      <xsl:apply-templates/>
    </xsl:element>
  </xsl:template>

  <xsl:template name="sidebarauthordate">
    <xsl:param name="context"/>
    <xsl:element name="div" namespace="{$html_ns}">
        <xsl:attribute name="class">ltx_sidebar_authors</xsl:attribute>
        <xsl:if test="ltx:creator[@role='author']">
          <xsl:text>&#x0A;</xsl:text>
          <xsl:element name="div" namespace="{$html_ns}">
            <xsl:attribute name="class">ltx_authors</xsl:attribute>
            <xsl:apply-templates select="ltx:creator[@role='author']" mode="intitle">
              <xsl:with-param name="context" select="$context"/>
            </xsl:apply-templates>
          </xsl:element>
        </xsl:if>
      <xsl:call-template name="dates">
        <xsl:with-param name="context" select="$context"/>
        <xsl:with-param name="dates" select="ltx:date"/>
      </xsl:call-template>
    </xsl:element>
  </xsl:template>

  <!-- try to accomodate multiple authors in single block, vs each one as a block -->
  <xsl:template name="authors">
    <xsl:param name="context"/>
    <xsl:if test="../ltx:creator[@role='author']">
      <xsl:text>&#x0A;</xsl:text>
      <xsl:element name="div" namespace="{$html_ns}">
        <xsl:attribute name="class">ltx_authors</xsl:attribute>
        <xsl:apply-templates select="../ltx:creator[@role='author']" mode="intitle">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
      </xsl:element>
    </xsl:if>
  </xsl:template>

  <xsl:strip-space elements="ltx:creator ltx:contact"/>

  <xsl:template match="ltx:creator[@role='cv']">
      <div class="flex-grid">
      <div class="col-25">
        <h1 class="author-name">
          <xsl:value-of select="f:plain-text(ltx:contact[@role='firstname'])" />
          <xsl:text> </xsl:text>
          <xsl:value-of select="f:plain-text(ltx:contact[@role='familyname'])" />
        </h1>
        <xsl:if test="ltx:contact[@role='position']">
          <h3 class="author-title">
            <xsl:apply-templates select="ltx:contact[@role='position']" />
          </h3>
        </xsl:if>
      </div>
      <div class="col-25">
      </div>
      <div class="col-50">
        <h4 class="author-contact">
          <xsl:apply-templates select="ltx:contact[@role='address']" />
          <br class="ltx_break"/>
          <xsl:apply-templates select="ltx:contact[@role='mobile']" />
          <br class="ltx_break"/>
          <xsl:apply-templates select="ltx:contact[@role='email']" />
          <br class="ltx_break"/>
          <xsl:apply-templates select="ltx:contact[@role='orcid']" />
          <br class="ltx_break"/>
          <xsl:apply-templates select="ltx:contact[@role='homepage']" />
       </h4>
      </div>
    </div>
  </xsl:template>

  <!-- A letter's sender and addressee (the g-brief classes, OXIDIZED_DESIGN_DIVERGENCES #412; witnesses
       g-brief/beispiel2, cv/ApplicationLetter): rendered in place as a block, the name and then each contact, its
       label (the class's, when it prints one) apart from the value (see LaTeXML.css). -->
  <xsl:template match="ltx:creator[@role='sender' or @role='addressee']">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="div" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="ltx:personname">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="ltx:contact" mode="letter">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <!-- A contact of a letter's sender or addressee: as ltx:contact, with a separator after its label (the classes'
       labels, "Telefon:", end without one). -->
  <xsl:template match="ltx:contact" mode="letter">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:if test="@name">
        <xsl:element name="span" namespace="{$html_ns}">
          <xsl:attribute name="class">ltx_contact_name</xsl:attribute>
          <xsl:value-of select="@name"/>
        </xsl:element>
        <xsl:text> </xsl:text>
      </xsl:if>
      <xsl:apply-templates select="." mode="inner">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:creator"/>

  <!-- A unit without a title (not a sidebar, which has its own): no maketitle runs, so the first of its authors,
       pubnotes, subtitles and dates renders them all in maketitle's order, every pubnote as metadata. Witnesses exam-n's
       `\author`, brandeis-problemset, harnon-cv, 2006.12592, 1504.03712, 2501.07938 (OXIDIZED_DESIGN_DIVERGENCES #434).
       A pattern per element name: a `*[…]` pattern, tested on every element, ran 2501.06616 past the post timeout. -->
  <xsl:template match="ltx:creator[@role='author'][not(../ltx:title)][not(parent::ltx:sidebar)]
                         [not(preceding-sibling::ltx:creator[@role='author'] | preceding-sibling::ltx:pubnote
                              | preceding-sibling::ltx:subtitle | preceding-sibling::ltx:date)]
                       | ltx:pubnote[not(../ltx:title)][not(parent::ltx:sidebar)]
                         [not(preceding-sibling::ltx:creator[@role='author'] | preceding-sibling::ltx:pubnote
                              | preceding-sibling::ltx:subtitle | preceding-sibling::ltx:date)]
                       | ltx:subtitle[not(../ltx:title)][not(parent::ltx:sidebar)]
                         [not(preceding-sibling::ltx:creator[@role='author'] | preceding-sibling::ltx:pubnote
                              | preceding-sibling::ltx:subtitle | preceding-sibling::ltx:date)]
                       | ltx:date[not(../ltx:title)][not(parent::ltx:sidebar)]
                         [not(preceding-sibling::ltx:creator[@role='author'] | preceding-sibling::ltx:pubnote
                              | preceding-sibling::ltx:subtitle | preceding-sibling::ltx:date)]">
    <xsl:param name="context"/>
    <xsl:if test="../ltx:pubnote">
      <xsl:text>&#x0A;</xsl:text>
      <xsl:call-template name="pubnotes">
        <xsl:with-param name="context" select="$context"/>
        <xsl:with-param name="extra_class" select="'ltx_pubnotes_meta'"/>
      </xsl:call-template>
    </xsl:if>
    <xsl:apply-templates select="../ltx:subtitle" mode="intitle">
      <xsl:with-param name="context" select="$context"/>
    </xsl:apply-templates>
    <xsl:call-template name="authors">
      <xsl:with-param name="context" select="$context"/>
    </xsl:call-template>
    <xsl:if test="parent::ltx:document or not($maketitle_has_up_nav)">
      <xsl:call-template name="dates">
        <xsl:with-param name="context" select="$context"/>
        <xsl:with-param name="dates" select="../ltx:date"/>
      </xsl:call-template>
    </xsl:if>
  </xsl:template>

  <!-- latexml-oxide (OXIDIZED_DESIGN #479): an author with metadata (ltx:rdf children, e.g. an AASTeX 7 address the
       PDF does not print) is the RDFa subject of it, a schema:Person. A mode of its own, so that a format without RDFa
       (LaTeXML-epub3.xsl) can drop it with the ltx:rdf. -->
  <xsl:template match="ltx:creator" mode="rdfa-subject">
    <xsl:if test="ltx:rdf and not(@typeof)">
      <xsl:attribute name="typeof">schema:Person</xsl:attribute>
    </xsl:if>
  </xsl:template>

  <!-- Format an author 'inline' as part of an author block -->
  <xsl:template match="ltx:creator[@role='author']" mode="intitle">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:if test="@before">
      <xsl:element name="span" namespace="{$html_ns}">
        <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
        <xsl:attribute name="class">ltx_author_before</xsl:attribute>
        <xsl:value-of select="@before"/>
      </xsl:element>
    </xsl:if>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="rdfa-subject"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <!-- The author's ORCID iD badge is rendered as a sibling of the name inside
           a thin inline wrapper, so "Name  iD" share one line (the creator is a
           flex column; a bare sibling, or a badge left in the author-notes group,
           would drop to its own line). The badge is NOT inside the personname span,
           and every other contact (affiliation, email, thanks, …) still goes to
           the author-notes group. html_feedback #6571, #4958, #4930, #1211. -->
      <!-- SURPASS (latexml-oxide OXIDIZED_DESIGN #156, #1052): the name is the name alone, so every marked note, of any
           role, follows it here in document order with the badge, its mark on the name (0801.1438). -->
      <!-- (a shared unmarked note too, one copy carrying the page's generated mark: OXIDIZED_DESIGN_DIVERGENCES #1059) -->
      <xsl:variable name="annotations"
                    select="ltx:contact[@role='orcid'] | ltx:note[normalize-space(@mark) or @idref or key('f:creator-note',concat('C&#x9;',@xml:id))]"/>
      <xsl:choose>
        <xsl:when test="$annotations">
          <xsl:element name="span" namespace="{$html_ns}">
            <xsl:attribute name="class">ltx_annotated_personname</xsl:attribute>
            <xsl:apply-templates select="ltx:personname">
              <xsl:with-param name="context" select="$innercontext"/>
              <xsl:with-param name="trailing_newline"
                              select="not(ltx:note[normalize-space(@mark) or @idref or key('f:creator-note',concat('C&#x9;',@xml:id))])"/>
            </xsl:apply-templates>
            <xsl:apply-templates select="$annotations">
              <xsl:with-param name="context" select="$innercontext"/>
            </xsl:apply-templates>
          </xsl:element>
        </xsl:when>
        <xsl:otherwise>
          <xsl:apply-templates select="ltx:personname">
            <xsl:with-param name="context" select="$innercontext"/>
          </xsl:apply-templates>
        </xsl:otherwise>
      </xsl:choose>
      <xsl:apply-templates select="ltx:note[not(normalize-space(@mark) or @idref or key('f:creator-note',concat('C&#x9;',@xml:id)))]">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <!-- the author's metadata: hidden RDFa spans (span.ltx_rdf), OXIDIZED_DESIGN #479 -->
      <xsl:apply-templates select="ltx:rdf">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:if test="ltx:contact[not(@role='orcid')]">
        <xsl:call-template name="author_notes">
          <xsl:with-param name="context" select="$innercontext"/>
        </xsl:call-template>
      </xsl:if>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
    </xsl:element>
    <xsl:if test="@after">
      <xsl:element name="span" namespace="{$html_ns}">
        <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
        <xsl:attribute name="class">ltx_author_after</xsl:attribute>
        <xsl:value-of select="@after"/>
      </xsl:element>
    </xsl:if>
  </xsl:template>

  <xsl:template name="author_notes">
    <xsl:param name="context"/>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:attribute name="class">ltx_author_notes</xsl:attribute>
      <xsl:element name="span" namespace="{$html_ns}">
        <xsl:attribute name="class">ltx_author_notes_content</xsl:attribute>
        <!-- orcid is rendered as a name-sibling badge (see creator[@role='author']),
             not in this notes group. -->
        <xsl:apply-templates select="ltx:contact[not(@role='orcid')]">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
      </xsl:element>
    </xsl:element>
  </xsl:template>

  <xsl:preserve-space elements="ltx:personname"/>
  <xsl:template match="ltx:personname">
    <xsl:param name="context"/>
    <!-- (latexml-oxide #1052) false before a note's mark: no space between the name and its mark,
         which a line may not break there -->
    <xsl:param name="trailing_newline" select="true()"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:choose>
        <xsl:when test="@href">
          <xsl:element name="a" namespace="{$html_ns}">
            <xsl:attribute name="href"><xsl:value-of select="f:url(@href)"/></xsl:attribute>
            <xsl:apply-templates>
              <xsl:with-param name="context" select="$innercontext"/>
            </xsl:apply-templates>
          </xsl:element>
        </xsl:when>
        <xsl:otherwise>
          <xsl:apply-templates>
            <xsl:with-param name="context" select="$innercontext"/>
          </xsl:apply-templates>
        </xsl:otherwise>
      </xsl:choose>
      <xsl:if test="$trailing_newline">
        <xsl:text>&#x0A;</xsl:text>
      </xsl:if>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <xsl:preserve-space elements="ltx:contact"/>

  <xsl:template match="ltx:contact">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes">
      </xsl:call-template>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:if test="@name">
        <xsl:element name="span" namespace="{$html_ns}">
          <xsl:attribute name="class">ltx_contact_name</xsl:attribute>
          <xsl:value-of select="@name"/>
        </xsl:element>
      </xsl:if>
      <xsl:apply-templates select="." mode="inner">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:contact" mode="inner">
    <xsl:param name="context"/>
    <xsl:apply-templates/>
  </xsl:template>

  <!-- The address a contact links to: its own text, or, when the address sits in an element of its own (a font
       change, \texttt), the first text inside it. Perl takes text() alone, so such a contact linked to `mailto:`
       alone. An address held in typewriter runs, split by a character set in another font (a typewriter address's
       `$\sim$`, 1601.02576), is all of its text, not the one character between the runs. (A nested run's font is only
       its change from the run around it, so an italic or bold run inside the address is still the address.) -->
  <xsl:template name="contact-address">
    <xsl:choose>
      <xsl:when test="* and not(*[not(self::ltx:text[contains(@font,'typewriter')])])">
        <xsl:value-of select="normalize-space(f:plain-text(.))"/>
      </xsl:when>
      <xsl:when test="text()[normalize-space()]">
        <xsl:value-of select="normalize-space(text()[normalize-space()][1])"/>
      </xsl:when>
      <xsl:otherwise>
        <xsl:value-of select="normalize-space(f:plain-text((.//text()[normalize-space(f:plain-text(.))])[1]))"/>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <!-- (latexml-oxide) A contact with no link of its own (f:contact-refs) gets one around its text; a note of it
       that holds a link is set after that link, not inside it (a link in a link is invalid). -->
  <xsl:template match="ltx:contact[@role='email']" mode="inner">
    <xsl:param name="context"/>
    <xsl:choose>
      <xsl:when test="f:contact-refs(.)"> <!--Already formatted as link?-->
        <xsl:apply-templates/>
      </xsl:when>
      <xsl:otherwise>
        <xsl:element name="a" namespace="{$html_ns}">
          <xsl:attribute name="href">
            <xsl:text>mailto:</xsl:text>
            <xsl:call-template name="contact-address"/>
          </xsl:attribute>
          <xsl:apply-templates select="node()[not(self::ltx:note[.//ltx:ref])]"/>
        </xsl:element>
        <xsl:apply-templates select="ltx:note[.//ltx:ref]"/>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <xsl:template match="ltx:contact[@role='orcid']" mode="inner">
    <xsl:param name="context"/>
    <xsl:choose>
      <!-- (latexml-oxide) at any depth, as email and url: ours sits in a sup (2201.07362, 2302.01163, 2208.08888) -->
      <xsl:when test="f:contact-refs(.)"> <!--Already formatted as link?-->
        <xsl:apply-templates/>
      </xsl:when>
      <xsl:otherwise>
        <xsl:element name="a" namespace="{$html_ns}">
          <xsl:attribute name="href">
            <xsl:text>https://orcid.org/</xsl:text>
            <xsl:call-template name="contact-address"/>
          </xsl:attribute>
          <xsl:apply-templates select="node()[not(self::ltx:note[.//ltx:ref])]"/>
        </xsl:element>
        <xsl:apply-templates select="ltx:note[.//ltx:ref]"/>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <xsl:template match="ltx:contact[@role='url']" mode="inner">
    <xsl:param name="context"/>
    <xsl:choose>
      <xsl:when test="f:contact-refs(.)"> <!--Already formatted as link?-->
        <xsl:apply-templates/>
      </xsl:when>
      <xsl:otherwise>
        <xsl:element name="a" namespace="{$html_ns}">
          <xsl:attribute name="href"><xsl:call-template name="contact-address"/></xsl:attribute>
          <xsl:apply-templates select="node()[not(self::ltx:note[.//ltx:ref])]"/>
        </xsl:element>
        <xsl:apply-templates select="ltx:note[.//ltx:ref]"/>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <!-- If we want to deduce style & children, we could set this up as a parameter option -->
  <xsl:template match="*|/" mode="auto-toc"/>

  <!-- only place the date & subtitle within the title treatment (or a titleless unit's head block) -->
  <xsl:preserve-space elements="ltx:date"/>
  <xsl:template match="ltx:date"/>

  <xsl:template name="dates">
    <xsl:param name="context"/>
    <xsl:param name="dates" select="ltx:date"/>
    <xsl:if test="$dates and normalize-space(string($dates))">
      <xsl:text>&#x0A;</xsl:text>
      <!-- Originally, html5 seemed to suggest we might use h2 here, but that is retracted-->
      <xsl:element name="div" namespace="{$html_ns}">
        <xsl:attribute name="class">ltx_dates</xsl:attribute>
        <!-- Carry the date's source provenance (e.g. the data:sourcepos that
             source-map mode stamps) onto the combined dates div. The ltx:date
             is rendered inline (mode=intitle) with no per-date wrapper element,
             so this div is the only host for its locator; copy from the first
             date (the common single-date case is content-exact). -->
        <xsl:for-each select="$dates[1]">
          <xsl:call-template name="copy_foreign_attributes"/>
        </xsl:for-each>
        <xsl:apply-templates select="." mode="begin">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
        <!-- arXiv html_feedback #1934 / OXIDIZED_DESIGN #102: render the date
             bare, with no surrounding parentheses. No LaTeX puts parens around
             \date (titlepage or inline), so the long-standing LaTeXML `(date)`
             convention is a pure fidelity gap vs the PDF. Surpass-Perl: Perl's
             XSLT still emits the parens here. -->
        <!-- Next best thing to a sensible sorting? -->
        <xsl:apply-templates select="$dates[not(@name)]" mode="intitle">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
        <xsl:apply-templates select="$dates[@name]" mode="intitle">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
        <xsl:apply-templates select="." mode="end">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
      </xsl:element>
    </xsl:if>
  </xsl:template>

  <xsl:template match="ltx:date" mode="intitle">
    <xsl:param name="context"/>
    <xsl:if test="@name"><xsl:value-of select="@name"/><xsl:text> </xsl:text></xsl:if>
    <xsl:apply-templates select="node()">
      <xsl:with-param name="context" select="$context"/>
    </xsl:apply-templates>
    <xsl:if test="following-sibling::ltx:date"><xsl:text>; </xsl:text></xsl:if>
  </xsl:template>

  <xsl:preserve-space elements="ltx:subtitle"/>
  <xsl:template match="ltx:subtitle"/>

  <!-- NOTE: Probably should support font, punct, etc, right? -->
  <xsl:template match="ltx:subtitle" mode="intitle">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <!-- Originally, html5 seemed to suggest using h2 here, but that is retracted-->
    <xsl:element name="div" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:text>&#x0A;</xsl:text>
    </xsl:element>
  </xsl:template>

  <xsl:preserve-space elements="ltx:toctitle"/>
  <xsl:template match="ltx:toctitle"/>

  <!-- ======================================================================
       Indices
       ====================================================================== -->

  <xsl:strip-space elements="ltx:indexlist ltx:indexentry"/>

  <xsl:template match="ltx:indexlist">
    <xsl:param name="context"/>
    <xsl:choose>
      <xsl:when test="$USE_TWOCOLUMN_INDEX and not(ancestor::ltx:indexlist)">
        <xsl:apply-templates select="." mode="twocolumn">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
      </xsl:when>
      <xsl:otherwise>
        <xsl:text>&#x0A;</xsl:text>
        <xsl:element name="ul" namespace="{$html_ns}">
          <xsl:call-template name="add_id"/>
          <xsl:call-template name="add_attributes"/>
          <xsl:apply-templates select="." mode="begin">
            <xsl:with-param name="context" select="$context"/>
          </xsl:apply-templates>
          <xsl:apply-templates>
            <xsl:with-param name="context" select="$context"/>
          </xsl:apply-templates>
          <xsl:apply-templates select="." mode="end">
            <xsl:with-param name="context" select="$context"/>
          </xsl:apply-templates>
        </xsl:element>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <xsl:template match="ltx:indexlist" mode="twocolumn">
    <xsl:param name="context"/>
    <xsl:param name="items"    select="ltx:indexentry"/>
    <xsl:param name="lines"    select="descendant::ltx:indexphrase"/>
    <xsl:param name="halflines" select="ceiling(count($lines) div 2)"/>
    <xsl:param name="miditem"
               select="count($lines[position() &lt; $halflines]/ancestor::ltx:indexentry[parent::ltx:indexlist[parent::ltx:index]]) + 1"/>
    <xsl:call-template name="split-columns">
      <xsl:with-param name="context" select="$context"/>
      <xsl:with-param name="wrapper" select="'ul'"/>
      <xsl:with-param name="items"   select="$items"/>
      <xsl:with-param name="miditem" select="$miditem"/>
    </xsl:call-template>
  </xsl:template>

  <xsl:template match="ltx:indexentry">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="li" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="ltx:indexphrase">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="ltx:indexrefs">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="ltx:indexlist">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <xsl:preserve-space elements="ltx:indexrefs"/>
  <xsl:template match="ltx:indexrefs">
    <xsl:param name="context"/>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:variable name="innercontext" select="'inline'"/><!-- override -->
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:apply-templates>
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$innercontext"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <!-- ======================================================================
       Glossaries
       ====================================================================== -->

  <xsl:strip-space elements="ltx:glossarlist ltx:glossaryentry"/>

  <xsl:template match="ltx:glossarylist">
    <xsl:param name="context"/>
    <xsl:choose>
      <xsl:when test="$USE_TWOCOLUMN_GLOSSARY">
        <xsl:apply-templates select="." mode="twocolumn">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
      </xsl:when>
      <xsl:otherwise>
        <xsl:text>&#x0A;</xsl:text>
        <xsl:element name="dl" namespace="{$html_ns}">
          <xsl:call-template name="add_id"/>
          <xsl:call-template name="add_attributes"/>
          <xsl:apply-templates select="." mode="begin">
            <xsl:with-param name="context" select="$context"/>
          </xsl:apply-templates>
          <xsl:apply-templates select="ltx:glossaryentry">
            <xsl:with-param name="context" select="$context"/>
          </xsl:apply-templates>
          <xsl:apply-templates select="." mode="end">
            <xsl:with-param name="context" select="$context"/>
          </xsl:apply-templates>
        </xsl:element>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <xsl:template match="ltx:glossarylist" mode="twocolumn">
    <xsl:param name="context"/>
    <xsl:param name="items"    select="ltx:glossaryentry"/>
    <xsl:param name="miditem"
               select="ceiling(count($items) div 2)+1"/>
    <xsl:call-template name="split-columns">
      <xsl:with-param name="context" select="$context"/>
      <xsl:with-param name="wrapper" select="'dl'"/>
      <xsl:with-param name="items"   select="$items"/>
      <xsl:with-param name="miditem" select="$miditem"/>
    </xsl:call-template>
  </xsl:template>

  <xsl:template match="ltx:glossaryentry">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="dt" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="add_attributes"/>
      <xsl:apply-templates select="." mode="begin">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="ltx:glossaryphrase[@role='label']">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
    </xsl:element>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="dd" namespace="{$html_ns}">
      <xsl:apply-templates select="ltx:glossaryphrase[@role='definition']">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="ltx:indexrefs">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
      <xsl:apply-templates select="." mode="end">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
    </xsl:element>
  </xsl:template>

  <xsl:preserve-space elements="ltx:glossaryphrase"/>
  <xsl:template match="ltx:glossaryphrase[@role='acronym']"/>
</xsl:stylesheet>
