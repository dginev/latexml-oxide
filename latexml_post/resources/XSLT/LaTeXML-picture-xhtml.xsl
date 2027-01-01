<?xml version="1.0" encoding="utf-8"?>
<!--
/=====================================================================\
|  LaTeXML-picture-svg.xsl                                            |
|  Converting pictures to SVG for xhtml                               |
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
    xmlns:svg   = "http://www.w3.org/2000/svg"
    xmlns:f     = "http://dlmf.nist.gov/LaTeXML/functions"
    xmlns:xlink = "http://www.w3.org/1999/xlink"
    extension-element-prefixes="f"
    exclude-result-prefixes = "ltx f svg">

  <xsl:param name="SVG_NAMESPACE">http://www.w3.org/2000/svg</xsl:param>
  <xsl:param name="USE_SVG">true</xsl:param>

  <xsl:strip-space elements="ltx:picture svg:*"/>
  <!-- A space between a text's runs (its tspans) is a word space, as in ltx:text. -->
  <xsl:preserve-space elements="svg:text svg:tspan"/>

  <!-- The namespace to use on SVG elements (typically SVG_NAMESPACE or none) -->
  <xsl:param name="svg_ns">
    <xsl:value-of select="f:if($USE_NAMESPACES,$SVG_NAMESPACE,'')"/>
  </xsl:param>

  <xsl:template match="ltx:picture">
    <xsl:call-template name="picture_line"/>
  </xsl:template>

  <!-- (latexml-oxide) Pictures with nothing between them in a paragraph or a float's body, where a `\par` leaves a
       mark, are one line of TeX's: xfig's overlay (`\centering\input{x.pstex_t}`) is its drawing in a `picture(0,0)`
       and its labels in a second picture, set on one centred line, the drawing over the labels. So a run is one
       `span.ltx_picture_line` carrying its `ltx_centering` (1104.2983 S1.F1, 0909.4013, math0410336, 1712.02271
       figure2; OXIDIZED_DESIGN_DIVERGENCES #1323). In an `ltx:p` any text ends a run, white space too: it is TeX's
       interword glue. A float's body keeps no space between pictures, so white space there is only indentation.
       Under any other parent an svg is a run of its own (`svg:*`). Each template, `xsl:when` and `xsl:if` around a
       nested drawing is a unit of libxslt's depth limit of 1,000: a level of a label's picture costs 14. -->
  <xsl:template match="ltx:p/svg:svg | ltx:figure/svg:svg | ltx:table/svg:svg | ltx:float/svg:svg" priority="1">
    <xsl:call-template name="picture_line"/>
  </xsl:template>

  <xsl:template name="picture_line">
    <xsl:choose>
      <xsl:when test="not(parent::ltx:p or parent::ltx:figure or parent::ltx:table or parent::ltx:float)">
        <xsl:call-template name="picture_item"/>
      </xsl:when>
      <!-- In a panel row each panel is a cell of its own, and the pictures of a run that are no panel join the cell of
           the panel after them, or of the run's last one. -->
      <xsl:when test="contains(@class,'ltx_figure_panel') and not(parent::ltx:p) and ../*[contains(@class,'ltx_figure_panel')][2]">
        <xsl:variable name="prev_stop" select="preceding-sibling::node()[self::text()[parent::ltx:p or normalize-space()]
                                               or self::*[not(self::svg:svg or self::ltx:picture)]][1]"/>
        <xsl:variable name="next_stop" select="following-sibling::node()[self::text()[parent::ltx:p or normalize-space()]
                                               or self::*[not(self::svg:svg or self::ltx:picture)]][1]"/>
        <xsl:variable name="n_after" select="count(following-sibling::node())
                                             - count($next_stop/following-sibling::node()) - count($next_stop)"/>
        <xsl:variable name="after" select="following-sibling::node()[position() &lt;= $n_after][self::svg:svg or self::ltx:picture]"/>
        <xsl:variable name="prev_panel"
                      select="(preceding-sibling::node()[self::svg:svg or self::ltx:picture][contains(@class,'ltx_figure_panel')][1] | $prev_stop)[last()]"/>
        <xsl:variable name="n_lead" select="count(preceding-sibling::node())
                                            - count($prev_panel/preceding-sibling::node()) - count($prev_panel)"/>
        <xsl:call-template name="picture_line_span">
          <xsl:with-param name="lead" select="preceding-sibling::node()[position() &lt;= $n_lead][self::svg:svg or self::ltx:picture]"/>
          <xsl:with-param name="trail" select="$after[not($after[contains(@class,'ltx_figure_panel')])]"/>
        </xsl:call-template>
      </xsl:when>
      <xsl:otherwise>
        <!-- Elsewhere the run's first picture writes it, known by single `[1]` steps back past comments, processing
             instructions and (out of an `ltx:p`) white space; no recursion, so a run of thousands is no deeper. -->
        <xsl:variable name="p1" select="preceding-sibling::node()[1]"/>
        <xsl:variable name="p2"
                      select="$p1[not(self::* or self::text()[parent::ltx:p or normalize-space()])]/preceding-sibling::node()[1]"/>
        <xsl:variable name="prev"
                      select="$p1[self::* or self::text()[parent::ltx:p or normalize-space()]] | $p2[self::* or self::text()[parent::ltx:p or normalize-space()]]
                              | $p2[not(self::* or self::text()[parent::ltx:p or normalize-space()])]/preceding-sibling::node()[self::* or self::text()[parent::ltx:p or normalize-space()]][1]"/>
        <xsl:if test="not($prev[self::svg:svg or self::ltx:picture])">
          <xsl:variable name="n1" select="following-sibling::node()[1]"/>
          <xsl:variable name="n2"
                        select="$n1[not(self::* or self::text()[parent::ltx:p or normalize-space()])]/following-sibling::node()[1]"/>
          <xsl:variable name="next"
                        select="$n1[self::* or self::text()[parent::ltx:p or normalize-space()]] | $n2[self::* or self::text()[parent::ltx:p or normalize-space()]]
                                | $n2[not(self::* or self::text()[parent::ltx:p or normalize-space()])]/following-sibling::node()[self::* or self::text()[parent::ltx:p or normalize-space()]][1]"/>
          <xsl:choose>
            <xsl:when test="not($next[self::svg:svg or self::ltx:picture])">
              <xsl:call-template name="picture_item"/>
            </xsl:when>
            <xsl:otherwise>
              <xsl:variable name="next_stop" select="following-sibling::node()[self::text()[parent::ltx:p or normalize-space()]
                                               or self::*[not(self::svg:svg or self::ltx:picture)]][1]"/>
              <xsl:variable name="n_after" select="count(following-sibling::node())
                                                   - count($next_stop/following-sibling::node()) - count($next_stop)"/>
              <xsl:variable name="after" select="following-sibling::node()[position() &lt;= $n_after][self::svg:svg or self::ltx:picture]"/>
              <!-- In a panel row a run with a panel is written by its panels. -->
              <xsl:if test="not($after[contains(@class,'ltx_figure_panel')] and not(parent::ltx:p) and ../*[contains(@class,'ltx_figure_panel')][2])">
                <xsl:call-template name="picture_line_span">
                  <xsl:with-param name="trail" select="$after"/>
                </xsl:call-template>
              </xsl:if>
            </xsl:otherwise>
          </xsl:choose>
        </xsl:if>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <!-- The picture with the run's pictures $lead before it and $trail after it, on one line that carries their centring
       (no node-set union: its document-order sort costs a long run dear). -->
  <xsl:template name="picture_line_span">
    <xsl:param name="lead" select="/.."/>
    <xsl:param name="trail" select="/.."/>
    <xsl:choose>
      <xsl:when test="$lead or $trail">
        <xsl:element name="span" namespace="{$html_ns}">
          <xsl:attribute name="class">
            <xsl:text>ltx_picture_line</xsl:text>
            <xsl:if test="contains(concat(' ',normalize-space(@class),' '),' ltx_centering ')
                          or $lead[contains(concat(' ',normalize-space(@class),' '),' ltx_centering ')]
                          or $trail[contains(concat(' ',normalize-space(@class),' '),' ltx_centering ')]">
              <xsl:text> ltx_centering</xsl:text>
            </xsl:if>
          </xsl:attribute>
          <xsl:for-each select="$lead">
            <xsl:call-template name="picture_line_item"/>
          </xsl:for-each>
          <xsl:call-template name="picture_line_item"/>
          <xsl:for-each select="$trail">
            <xsl:call-template name="picture_line_item"/>
          </xsl:for-each>
        </xsl:element>
      </xsl:when>
      <xsl:otherwise>
        <xsl:call-template name="picture_item"/>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <!-- A picture on a line: the line carries its centring. -->
  <xsl:template name="picture_line_item">
    <xsl:choose>
      <xsl:when test="self::svg:svg">
        <xsl:call-template name="svg_element">
          <xsl:with-param name="drop_class" select="'ltx_centering'"/>
        </xsl:call-template>
      </xsl:when>
      <xsl:otherwise>
        <xsl:call-template name="picture_as">
          <xsl:with-param name="drop_class" select="'ltx_centering'"/>
        </xsl:call-template>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <xsl:template name="picture_item">
    <xsl:choose>
      <xsl:when test="self::svg:svg">
        <xsl:call-template name="svg_element"/>
      </xsl:when>
      <xsl:otherwise>
        <xsl:call-template name="picture_as"/>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <!-- The class list without the token $drop. -->
  <xsl:template name="without_class">
    <xsl:param name="classes"/>
    <xsl:param name="drop"/>
    <xsl:variable name="padded" select="concat(' ',normalize-space($classes),' ')"/>
    <xsl:choose>
      <xsl:when test="contains($padded,concat(' ',$drop,' '))">
        <xsl:value-of select="normalize-space(concat(substring-before($padded,concat(' ',$drop,' ')),' ',
                                                     substring-after($padded,concat(' ',$drop,' '))))"/>
      </xsl:when>
      <xsl:otherwise>
        <xsl:value-of select="normalize-space($classes)"/>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <!-- `add_attributes` (LaTeXML-common.xsl), less the class token $drop_class. -->
  <xsl:template name="picture_attributes">
    <xsl:param name="drop_class"/>
    <xsl:param name="extra_style" select="''"/>
    <xsl:choose>
      <xsl:when test="$drop_class">
        <xsl:call-template name="add_attribute">
          <xsl:with-param name="name" select="'class'"/>
          <xsl:with-param name="value">
            <xsl:call-template name="without_class">
              <xsl:with-param name="classes"><xsl:apply-templates select="." mode="classes"/></xsl:with-param>
              <xsl:with-param name="drop" select="$drop_class"/>
            </xsl:call-template>
          </xsl:with-param>
        </xsl:call-template>
        <xsl:call-template name="add_style">
          <xsl:with-param name="extra_style" select="string($extra_style)"/>
        </xsl:call-template>
        <xsl:apply-templates select="." mode="add_RDFa"/>
        <xsl:if test="@xml:lang">
          <xsl:apply-templates select="@xml:lang" mode="copy-attribute"/>
        </xsl:if>
        <xsl:call-template name="copy_foreign_attributes"/>
      </xsl:when>
      <xsl:otherwise>
        <xsl:call-template name="add_attributes">
          <xsl:with-param name="extra_style" select="$extra_style"/>
        </xsl:call-template>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <xsl:template name="picture_as">
    <xsl:param name="drop_class"/>
    <xsl:choose>
      <xsl:when test="svg:svg and $USE_SVG">
        <xsl:apply-templates select="." mode="as-svg">
          <xsl:with-param name="drop_class" select="$drop_class"/>
        </xsl:apply-templates>
      </xsl:when>
      <xsl:when test="@imagesrc">
        <xsl:apply-templates select="." mode="as-image">
          <xsl:with-param name="drop_class" select="$drop_class"/>
        </xsl:apply-templates>
      </xsl:when>
      <xsl:otherwise>
        <xsl:apply-templates select="." mode="as-TeX">
          <xsl:with-param name="drop_class" select="$drop_class"/>
        </xsl:apply-templates>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:template>

  <xsl:template match="ltx:picture" mode="as-image">
    <xsl:param name="drop_class"/>
    <xsl:element name="img" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="picture_attributes">
        <xsl:with-param name="drop_class" select="$drop_class"/>
        <xsl:with-param name="extra_style">
          <xsl:if test="@imagedepth">
            <xsl:value-of select="concat('vertical-align:-',@imagedepth,'px')"/>
          </xsl:if>
        </xsl:with-param>
      </xsl:call-template>
      <xsl:attribute name="src">
        <xsl:value-of select="f:url(@imagesrc)"/>
      </xsl:attribute>
      <xsl:if test="@imagewidth">
        <xsl:attribute name="width">
          <xsl:value-of select="@imagewidth"/>
        </xsl:attribute>
      </xsl:if>
      <xsl:if test="@imageheight">
        <xsl:attribute name="height">
          <xsl:value-of select="@imageheight"/>
        </xsl:attribute>
      </xsl:if>
      <xsl:if test="@tex">
        <xsl:attribute name="alt">
          <xsl:value-of select="@tex"/>
        </xsl:attribute>
      </xsl:if>
    </xsl:element>
  </xsl:template>

  <xsl:template match="ltx:picture" mode="as-TeX">
    <xsl:param name="drop_class"/>
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:call-template name="add_id"/>
      <xsl:call-template name="picture_attributes">
        <xsl:with-param name="drop_class" select="$drop_class"/>
      </xsl:call-template>
      <xsl:value-of select="@tex"/>
    </xsl:element>
  </xsl:template>

  <!-- Top level generated svg:svg element gets id & class from ltx:picture
       If ltx:picture/svg:svg had any of those, they got lost! -->
  <xsl:template match="ltx:picture" mode="as-svg">
    <xsl:param name="drop_class"/>
    <!-- Wrap in inline-block, to ensure CSS works (eg, mtext in Firefox) -->
    <xsl:element name="span" namespace="{$html_ns}">
      <xsl:attribute name="class">ltx_inline-block</xsl:attribute>
      <xsl:element name="svg" namespace="{$svg_ns}">
        <!-- copy id, class from parent ltx:picture, but do NOT derive css style from size -->
        <xsl:call-template name="add_id"/>
        <xsl:choose>
          <xsl:when test="$drop_class">
            <xsl:call-template name="add_attribute">
              <xsl:with-param name="name" select="'class'"/>
              <xsl:with-param name="value">
                <xsl:call-template name="without_class">
                  <!-- the svg's own class replaces the picture's, as below -->
                  <xsl:with-param name="classes">
                    <xsl:choose>
                      <xsl:when test="svg:svg/@class"><xsl:value-of select="svg:svg/@class"/></xsl:when>
                      <xsl:otherwise><xsl:apply-templates select="." mode="classes"/></xsl:otherwise>
                    </xsl:choose>
                  </xsl:with-param>
                  <xsl:with-param name="drop" select="$drop_class"/>
                </xsl:call-template>
              </xsl:with-param>
            </xsl:call-template>
          </xsl:when>
          <xsl:otherwise>
            <xsl:call-template name="add_classes"/>
          </xsl:otherwise>
        </xsl:choose>
        <xsl:call-template name="copy_foreign_attributes"/>
        <xsl:apply-templates select="." mode="add_RDFa"/>
        <!-- (latexml-oxide) the picture's fraction of its line box, as base-styling states an image's -->
        <xsl:variable name="fraction">
          <xsl:if test="number(@panelwidth) = number(@panelwidth)">
            <xsl:value-of select="concat('--ltx-panel-width:',number(@panelwidth),';')"/>
          </xsl:if>
        </xsl:variable>
        <xsl:if test="$fraction != ''">
          <xsl:attribute name="style"><xsl:value-of select="concat($fraction,svg:svg/@style)"/></xsl:attribute>
        </xsl:if>
        <!-- but copy other svg:svg attributes -->
        <xsl:for-each select="svg:svg/@*">
          <xsl:choose>
            <xsl:when test="$drop_class and name() = 'class'"/>
            <xsl:when test="$fraction != '' and name() = 'style'"/>
            <xsl:otherwise>
              <xsl:apply-templates select="." mode="copy-attribute"/>
            </xsl:otherwise>
          </xsl:choose>
        </xsl:for-each>
        <xsl:apply-templates select="svg:svg/*"/>
      </xsl:element>
    </xsl:element>
  </xsl:template>

  <xsl:template match="svg:*" name="svg_element">
    <xsl:param name="drop_class"/>
    <xsl:element name="{local-name()}" namespace="{$svg_ns}">
      <!-- prepare style attribute first -->
      <xsl:if test="@style or (@stroke and @stroke!='none') or (@fill and @fill!='none') or @color">
        <xsl:attribute name="style">
          <xsl:if test="@stroke and @stroke!='none'">
            <xsl:value-of select="concat('--ltx-stroke-color:',@stroke,';')"/>
          </xsl:if>
          <xsl:if test="@fill and @fill!='none'">
            <xsl:value-of select="concat('--ltx-fill-color:',@fill,';')"/>
          </xsl:if>
          <xsl:if test="@color">
            <xsl:value-of select="concat('--ltx-fg-color:',@color,';')"/>
          </xsl:if>
          <xsl:if test="@style">
            <xsl:value-of select="@style"/>
          </xsl:if>
        </xsl:attribute>
      </xsl:if>
      <xsl:for-each select="@*">
        <xsl:choose>
          <!--  Apparently no "xml:" is OK, and preferred in ePub ?
          <xsl:when test="local-name() = 'id'">
            <xsl:attribute name="{f:if($USE_NAMESPACES,'xml:id','id')}">
              <xsl:value-of select="."/>
            </xsl:attribute>
          </xsl:when>
          -->
          <!-- are these the attributes to watch for in svg? (urls)-->
          <xsl:when test="name() = 'href' or name() = 'src'">
            <xsl:attribute name="{local-name()}">
              <xsl:value-of select="f:url(.)"/>
            </xsl:attribute>
          </xsl:when>
          <!-- ignore style attribute here, handled separately -->
          <xsl:when test="name() = 'style'"></xsl:when>
          <xsl:when test="name() = 'class' and $drop_class">
            <xsl:call-template name="add_attribute">
              <xsl:with-param name="name" select="'class'"/>
              <xsl:with-param name="value">
                <xsl:call-template name="without_class">
                  <xsl:with-param name="classes" select="."/>
                  <xsl:with-param name="drop" select="$drop_class"/>
                </xsl:call-template>
              </xsl:with-param>
            </xsl:call-template>
          </xsl:when>
          <!-- Apparently, these attributes SHOULD have the xlink prefix, even in HTML5
          <xsl:when test="name()='xlink:href' or name()='xlink:role' or name()='xlink:arcrole'">
            <xsl:attribute name="{local-name()}"
                           namespace="{f:if($USE_NAMESPACES,namespace-uri(),'')}">
              <xsl:value-of select="f:url(.)"/>
            </xsl:attribute>
          </xsl:when>
          -->
          <xsl:when test="namespace-uri() = $SVG_NAMESPACE">
            <xsl:attribute name="{local-name()}" namespace="{f:if($USE_NAMESPACES,namespace-uri(),'')}">
              <xsl:value-of select="."/>
            </xsl:attribute>
          </xsl:when>
          <xsl:otherwise>
            <xsl:apply-templates select="." mode="copy-attribute"/>
          </xsl:otherwise>
        </xsl:choose>
      </xsl:for-each>
      <xsl:apply-templates select="self::*[local-name()!='foreignObject']/node()"/>
      <!-- If foreignObject in a DIFFERENT namespace, copy as foreign markup -->
      <xsl:if test="local-name()='foreignObject'">
        <!-- Wrap contents (twice) to support more CSS layout options -->
        <xsl:variable name="tag" select="f:if(*[descendant-or-self::ltx:tabular][f:holds-table(.)],'div','span')"/>
        <xsl:element name="{$tag}" namespace="{$html_ns}">
          <xsl:attribute name="class">ltx_foreignobject_container</xsl:attribute>
          <xsl:element name="{$tag}" namespace="{$html_ns}">
            <xsl:attribute name="class">ltx_foreignobject_content</xsl:attribute>

            <xsl:apply-templates mode='copy-foreign'/>
          </xsl:element>
        </xsl:element>
      </xsl:if>
    </xsl:element>
  </xsl:template>

  <!-- If we hit svg while copying "foreign" markup, resume as above -->
  <xsl:template match="svg:*" mode="copy-foreign">
    <xsl:apply-templates/>
  </xsl:template>

  <!-- Several xlink attributes refer to urls, so take care of url ajustment
       and also (presumably) the namespace prefix should be dropped when not using namespaces?
       Not even sure if these should just be ignored (except within svg, as above)-->
  <xsl:template match="@xlink:*" mode='copy-attribute'>
    <xsl:attribute name="{local-name()}" namespace="{f:if($USE_NAMESPACES,namespace-uri(),'')}">
      <xsl:value-of select="."/>
    </xsl:attribute>
  </xsl:template>

  <!-- (latexml-oxide) SVG draws nothing in a frame without width or height, so Firefox left out every label set in a
       box 0pt wide (1907.01464 Fig. 1; math/0701695 Fig. 1's grid): such a frame is a pixel wide, what it holds
       sticks out of it as before. -->
  <xsl:template match="svg:foreignObject/@width[. &lt;= 0] | svg:foreignObject/@height[. &lt;= 0]" mode='copy-attribute'>
    <xsl:attribute name="{local-name()}">1</xsl:attribute>
  </xsl:template>

  <xsl:template match="@xlink:href | @xlink:role | @xlink:arcrole" mode='copy-attribute'>
    <xsl:attribute name="{local-name()}" namespace="{f:if($USE_NAMESPACES,namespace-uri(),'')}">
      <xsl:value-of select="f:url(.)"/>
    </xsl:attribute>
  </xsl:template>

</xsl:stylesheet>
