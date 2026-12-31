<?xml version="1.0" encoding="utf-8"?>
<!--
/=====================================================================\
|  LaTeXML-para-xhtml.xsl                                             |
|  Converting various (logical) para-level elements to xhtml          |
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
    extension-element-prefixes="func f exsl"
    exclude-result-prefixes = "ltx f func exsl">

  <!-- ======================================================================
       Logical paragraphs
       ====================================================================== -->

  <!-- Most of these templates generate block-level elements but may appear
       in inline mode; they use f:blockelement so that they will generate
       a valid 'span' element instead.
       See the CONTEXT discussion in LaTeXML-common -->

  <xsl:strip-space elements="ltx:para ltx:inline-logical-block"/>

  <xsl:template match="ltx:para">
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

  <xsl:template match="ltx:logical-block">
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

  <xsl:template match="ltx:inline-logical-block">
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
       Theorems
       ====================================================================== -->

  <!-- theorem's title is in LaTeXML-structure-xhtml, where it's import precedence
       can be better managed -->
  <xsl:strip-space elements="ltx:theorem ltx:proof"/>

  <!-- Don't display tags; they're in the title -->
  <xsl:template match="ltx:theorem/ltx:tags | ltx:proof/ltx:tags"/>

  <xsl:template match="ltx:theorem | ltx:proof">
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

  <!-- ======================================================================
       Floating things; Figures & Tables
       ====================================================================== -->

  <xsl:strip-space elements="ltx:figure ltx:table ltx:float"/>

  <!-- Don't display tags; they're in the caption -->
  <xsl:template match="ltx:figure/ltx:tags | ltx:table/ltx:tags | ltx:float/ltx:tags"/>

  <xsl:template match="ltx:figure | ltx:table | ltx:float">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:choose>
      <xsl:when test="@angle | @xtranslate | @ytranslate | @xscale | @yscale ">
        <xsl:element name="div" namespace="{$html_ns}">
          <xsl:call-template name="add_id"/>
          <xsl:call-template name="add_attributes">
            <xsl:with-param name="extra_classes" select="'ltx_transformed_outer'"/>
          </xsl:call-template>
          <xsl:element name="div" namespace="{$html_ns}">
            <xsl:attribute name="class">ltx_transformed_inner</xsl:attribute>
            <xsl:call-template name="add_transformable_attributes"/>
            <xsl:apply-templates select="." mode="begin">
              <xsl:with-param name="context" select="$context"/>
            </xsl:apply-templates>
            <xsl:element name="{f:if($USE_HTML5,f:blockelement($context,'figure'),'div')}" namespace="{$html_ns}">
              <xsl:apply-templates select="." mode="inner">
                <xsl:with-param name="context" select="$context"/>
              </xsl:apply-templates>
            </xsl:element>
          </xsl:element>
        </xsl:element>
      </xsl:when>
      <xsl:otherwise>
        <xsl:element name="{f:if($USE_HTML5,f:blockelement($context,'figure'),'div')}" namespace="{$html_ns}">
          <xsl:call-template name="add_id"/>
          <xsl:call-template name="add_attributes"/>
          <xsl:apply-templates select="." mode="inner">
            <xsl:with-param name="context" select="$context"/>
          </xsl:apply-templates>
        </xsl:element>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <xsl:template match="ltx:figure | ltx:table | ltx:float" mode="inner">
    <xsl:param name="context"/>
    <xsl:apply-templates select="." mode="begin">
      <xsl:with-param name="context" select="$context"/>
    </xsl:apply-templates>
    <xsl:choose>
      <xsl:when test="count(*[contains(@class,'ltx_figure_panel')]) > 1">
        <xsl:text>&#x0A;</xsl:text>
        <xsl:variable name="from_figure" select="."/>
        <!-- init: in cases we have no caption, as well as any pre-caption content -->
          <xsl:call-template name="build_subfigure">
            <xsl:with-param name="context" select="$context"/>
            <xsl:with-param name="from_figure" select="$from_figure"/>
          </xsl:call-template>
        <!-- main flex panels: partition by captions -->
        <xsl:for-each select="ltx:caption">
          <xsl:call-template name="build_subfigure">
            <xsl:with-param name="context" select="$context"/>
            <xsl:with-param name="from_caption" select="."/>
            <xsl:with-param name="from_figure" select="$from_figure"/>
          </xsl:call-template>
        </xsl:for-each>
      </xsl:when>
      <xsl:otherwise>
        <xsl:apply-templates>
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
      </xsl:otherwise>
    </xsl:choose>
    <xsl:apply-templates select="." mode="end">
      <xsl:with-param name="context" select="$context"/>
    </xsl:apply-templates>
    <xsl:text>&#x0A;</xsl:text>
  </xsl:template>

  <xsl:preserve-space elements="ltx:caption"/>
  <xsl:template match="ltx:caption">
    <xsl:param name="context"/>
    <xsl:text>&#x0A;</xsl:text>
    <xsl:element name="{f:if($USE_HTML5,f:blockelement($context,'figcaption'),'div')}"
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
    </xsl:element>
  </xsl:template>

  <xsl:preserve-space elements="ltx:toccaption"/>
  <xsl:template match="ltx:toccaption"/>

  <!-- (latexml-oxide) the content of a box: as a float's, in rows, where it owns the rows of its panels (`panelcols`).
       A framed box and one in running text keep their images in line: no stylesheet sets a flex row there yet. -->
  <xsl:template name="box_content">
    <xsl:param name="context"/>
    <xsl:choose>
      <xsl:when test="@panelcols and not(@framed) and not($context = 'inline')">
        <xsl:call-template name="build_subfigure">
          <xsl:with-param name="context" select="$context"/>
          <xsl:with-param name="from_figure" select="."/>
        </xsl:call-template>
      </xsl:when>
      <xsl:otherwise>
        <xsl:apply-templates>
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <!-- (latexml-oxide) the width in px of a panel that holds one image and, at most, its caption: the image's, or its
       scaled or turned box's; else nothing. A drawing sizes what it holds itself. -->
  <func:function name="f:image-width">
    <xsl:param name="panel"/>
    <xsl:variable name="content" select="$panel/node()[self::* or (self::text() and normalize-space())]
      [not(self::ltx:caption or self::ltx:toccaption or self::ltx:tags or self::ltx:break)]"/>
    <xsl:variable name="inner"><xsl:if test="count($content)=1 and $panel[self::ltx:*][not(self::ltx:picture)]">
      <xsl:value-of select="f:image-width($content)"/></xsl:if></xsl:variable>
    <func:result><xsl:choose>
      <xsl:when test="$panel/self::ltx:graphics"><xsl:value-of select="$panel/@imagewidth"/></xsl:when>
      <xsl:when test="$inner != '' and $panel[@angle or @xscale or @yscale]">
        <xsl:value-of select="format-number(number(substring-before($panel/@width,'pt')) * 4 div 3,'0.#')"/></xsl:when>
      <xsl:otherwise><xsl:value-of select="$inner"/></xsl:otherwise>
    </xsl:choose></func:result>
  </func:function>

  <!-- (latexml-oxide) the image widths of each row of single-image panels whose widest is 1.2 times its narrowest or
       more, as " id=width id=width": a stylesheet that shares a row out weighs its cells by them (2010.00654 Fig. 16).
       All of a row or none, and none where every cell states `panelwidth`. An image alone in its row states its width
       where it is narrower than 320px (240pt, the narrowest print column): its share is no more than that part of the
       line, which ar5iv.css would fill with it (the 48px licence badge of 2208.14345). -->
  <xsl:template name="panel_weights">
    <xsl:param name="nodes"/>
    <xsl:param name="panels"/>
    <xsl:variable name="beyond" select="count($panels[last()]/following-sibling::*[contains(@class,'ltx_figure_panel')])"/>
    <!-- (each row's first panel; its row by counts, not by a comparison of every panel with every other) -->
    <xsl:for-each select="$panels[1]
        | $nodes[self::ltx:break]/following-sibling::*[contains(@class,'ltx_figure_panel')][1]">
      <xsl:variable name="rest" select="following-sibling::*[contains(@class,'ltx_figure_panel')]"/>
      <xsl:variable name="later"
        select="count(following-sibling::ltx:break[1]/following-sibling::*[contains(@class,'ltx_figure_panel')])"/>
      <xsl:variable name="others" select="count($rest) - f:max($later,$beyond)"/>
      <xsl:variable name="row" select=". | $rest[position() &lt;= $others]"/>
      <xsl:if test="$row[not(number(@panelwidth) = number(@panelwidth))]
                    and not($row[count(descendant-or-self::ltx:graphics) != 1])">
        <xsl:variable name="widths_tree">
          <!-- (a function call is dear: only for a panel that is no image itself) -->
          <xsl:for-each select="$row"><width id="{generate-id()}"><xsl:choose>
            <xsl:when test="self::ltx:graphics"><xsl:value-of select="@imagewidth"/></xsl:when>
            <xsl:otherwise><xsl:value-of select="f:image-width(.)"/></xsl:otherwise>
          </xsl:choose></width></xsl:for-each>
        </xsl:variable>
        <xsl:variable name="widths" select="exsl:node-set($widths_tree)/*"/>
        <xsl:variable name="narrowest" select="$widths[not($widths &lt; number(.))][1]"/>
        <xsl:if test="not($widths[not(number(.) &gt; 0)])
                      and ($others &gt; 0 and $widths &gt;= 1.2 * $narrowest or $others = 0 and $widths &lt; 320)">
          <xsl:for-each select="$widths"><xsl:value-of select="concat(' ',@id,'=',number(.))"/></xsl:for-each>
        </xsl:if>
      </xsl:if>
    </xsl:for-each>
    <xsl:text> </xsl:text>
  </xsl:template>

  <xsl:template name="build_subfigure">
    <xsl:param name="context"/>
    <xsl:param name="from_caption"/>
    <xsl:param name="from_figure"/>
    <!-- set up any potential panels for this subfigure -->
    <xsl:variable name="from_position">
      <xsl:choose>
        <xsl:when test="$from_caption">
          <xsl:value-of select="count($from_caption/preceding-sibling::node())+2"/>
        </xsl:when>
        <xsl:otherwise>1</xsl:otherwise>
      </xsl:choose>
    </xsl:variable>
    <xsl:variable name="to_position_check">
      <xsl:choose>
        <xsl:when test="$from_caption">
          <xsl:choose>
            <xsl:when test="$from_caption/following-sibling::ltx:caption[1]">
              <xsl:value-of select="count($from_caption/following-sibling::ltx:caption[1]/preceding-sibling::node())"/>
            </xsl:when>
            <xsl:otherwise>
              <xsl:value-of select="count($from_figure/node())"/>
            </xsl:otherwise>
          </xsl:choose>
        </xsl:when>
        <xsl:otherwise>
          <xsl:value-of select="count(ltx:caption[1]/preceding-sibling::node())"/>
        </xsl:otherwise>
      </xsl:choose>
    </xsl:variable>
    <xsl:variable name="to_position">
      <xsl:choose>
        <!-- note the edge case of a figure starting with an ltx:caption -->
        <xsl:when test="$to_position_check>0 or count(ltx:caption)>0">
          <xsl:value-of select="1+$to_position_check"/>
        </xsl:when>
        <xsl:otherwise>
          <!-- otherwise we are in a figure without captions, process in entirety -->
          <xsl:value-of select="count($from_figure/node())+1"/>
        </xsl:otherwise>
      </xsl:choose>
    </xsl:variable>
    <xsl:variable name="nodes_in_partition"
      select="$from_figure/node()[position()&gt;=$from_position and
        position() &lt; $to_position]"/>
    <xsl:variable name="figure_panels" select="$nodes_in_partition[contains(@class,'ltx_figure_panel')]"></xsl:variable>
    <xsl:variable name="panel_weights">
      <xsl:if test="count($figure_panels) &gt; 1 and $figure_panels[not(number(@panelwidth) = number(@panelwidth))]">
        <xsl:call-template name="panel_weights">
          <xsl:with-param name="nodes" select="$nodes_in_partition"/>
          <xsl:with-param name="panels" select="$figure_panels"/>
        </xsl:call-template>
      </xsl:if>
    </xsl:variable>
    <!-- first prepare the caption, if any, outside of the wrapping flex div -->
    <xsl:if test="$from_caption">
      <xsl:apply-templates select="$from_caption">
        <xsl:with-param name="context" select="$context"/>
      </xsl:apply-templates>
    </xsl:if>
    <!-- then prepare the flex subfigure(s) -->
    <xsl:choose><xsl:when test="$figure_panels">
      <xsl:element name="div" namespace="{$html_ns}">
        <xsl:attribute name="class">ltx_flex_figure<!--
        --><xsl:if test="self::ltx:table"> ltx_flex_table</xsl:if>
        </xsl:attribute>
        <xsl:text>&#x0A;</xsl:text>
        <xsl:for-each select="$nodes_in_partition">
          <xsl:choose>
            <xsl:when test="self::ltx:break">
              <xsl:element name="div" namespace="{$html_ns}">
                <xsl:attribute name="class">ltx_flex_break</xsl:attribute>
              </xsl:element>
            </xsl:when>
            <!-- (latexml-oxide) a box in a row of a box stands at its declared width; a cell would stretch it. A table
                 that took its minipage's class is no box (it is as wide as its columns): it has a cell (1603.07142) -->
            <xsl:when test="contains(@class,'ltx_figure_panel') and (parent::ltx:block or parent::ltx:inline-block)
                            and (contains(@class,'ltx_minipage') or contains(@class,'ltx_parbox'))
                            and not(self::ltx:tabular)">
              <xsl:apply-templates select=".">
                <xsl:with-param name="context" select="$context"/>
              </xsl:apply-templates>
            </xsl:when>
            <xsl:when test="contains(@class,'ltx_figure_panel')">
              <xsl:variable name="break_prior_pos">
                <xsl:choose>
                  <xsl:when test="preceding-sibling::ltx:break[1]">
                    <xsl:value-of select="1+count(preceding-sibling::ltx:break[1]/preceding-sibling::node())"/>
                  </xsl:when>
                  <xsl:otherwise>
                    <xsl:value-of select="$from_position"></xsl:value-of>
                  </xsl:otherwise>
                </xsl:choose>
              </xsl:variable>
              <xsl:variable name="break_post_pos">
                <xsl:choose>
                  <xsl:when test="following-sibling::ltx:break[1]">
                    <xsl:value-of select="1+count(following-sibling::ltx:break[1]/preceding-sibling::node())"/>
                  </xsl:when>
                  <xsl:otherwise>
                    <xsl:value-of select="$to_position"></xsl:value-of>
                  </xsl:otherwise>
                </xsl:choose>
              </xsl:variable>
              <xsl:variable name="panels_raw_count" select="count($from_figure/node()[
                  position() &gt;= $break_prior_pos and position() &lt; $break_post_pos
                  and contains(@class,'ltx_figure_panel')])"/>
              <xsl:variable name="panel_count_keyword">
                <xsl:choose>
                  <xsl:when test="$panels_raw_count &lt; 5">
                    <xsl:value-of select="$panels_raw_count"/>
                  </xsl:when>
                  <xsl:otherwise>many</xsl:otherwise>
                </xsl:choose>
              </xsl:variable>
              <xsl:element name="div" namespace="{$html_ns}">
                <xsl:attribute name="class">ltx_flex_cell ltx_flex_size_<xsl:value-of select="$panel_count_keyword"/></xsl:attribute>
                <!-- (latexml-oxide) the panel's width as a fraction of its row's line (OXIDIZED_DESIGN_DIVERGENCES
                     #887), on the flex item it sizes; only for a numeric value, written as the number -->
                <xsl:variable name="weight">
                  <xsl:if test="contains($panel_weights,'=')">
                    <xsl:value-of select="substring-before(substring-after($panel_weights,concat(' ',generate-id(),'=')),' ')"/>
                  </xsl:if>
                </xsl:variable>
                <xsl:if test="number(@panelwidth) = number(@panelwidth) or $weight != ''">
                  <xsl:attribute name="style">
                    <xsl:if test="number(@panelwidth) = number(@panelwidth)">
                      <xsl:value-of select="concat('--ltx-panel-width:',number(@panelwidth),';')"/>
                    </xsl:if>
                    <xsl:if test="$weight != ''">
                      <xsl:value-of select="concat('--ltx-panel-weight:',$weight,';')"/>
                    </xsl:if>
                  </xsl:attribute>
                </xsl:if>
                <xsl:apply-templates select=".">
                  <xsl:with-param name="context" select="$context"/>
                </xsl:apply-templates>
              </xsl:element>
            </xsl:when>
            <xsl:otherwise>
              <xsl:apply-templates select=".">
                <xsl:with-param name="context" select="$context"/>
              </xsl:apply-templates>
            </xsl:otherwise>
        </xsl:choose>
        </xsl:for-each>
      </xsl:element>
    </xsl:when>
    <xsl:otherwise>
      <xsl:for-each select="$nodes_in_partition">
        <xsl:apply-templates select=".">
          <xsl:with-param name="context" select="$context"/>
        </xsl:apply-templates>
      </xsl:for-each>
    </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

</xsl:stylesheet>
