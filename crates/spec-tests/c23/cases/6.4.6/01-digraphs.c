// clause: 6.4.6
// expect: run
// gcc: yes
// 6.4.6: the digraphs <: :> <% %> %: %:%: behave as [ ] { } # ##.
%:define JOIN(a, b) a %:%: b
%:define STR(x) %:x
int main(void) <%
  int a<:3:> = <% 1, 2, 3 %>;
  int JOIN(v, 1) = a<:2:>;
  if (v1 != 3) return __LINE__;
  const char *s = STR(ab);
  if (s[0] != 'a' || s[1] != 'b' || s[2] != 0) return __LINE__;
  return 0;
%>
