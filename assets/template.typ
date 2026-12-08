#import "theme.typ": *
#let horizontalRule = line(length: 100%, stroke: 0.5pt + luma(150))
#let divider = if "divider" in std { divider } else { horizontalRule }
$if(highlighting-definitions)$
$highlighting-definitions$
$endif$
$if(smart)$
$else$
#set smartquote(enabled: false)
$endif$
#show: theme.with(
$if(title)$
  title: [$title$],
$endif$
$if(subtitle)$
  subtitle: [$subtitle$],
$endif$
$if(author)$
  author: [$for(author)$$author$$sep$, $endfor$],
$endif$
$if(date)$
  date: [$date$],
$endif$
)

$body$
