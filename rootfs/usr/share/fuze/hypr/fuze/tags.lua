local M = {}

-- What follows `prefix` in the window's first tag that starts with it, and that whole tag.
function M.tag_with(window, prefix)
  for _, tag in ipairs(window.tags) do
    if tag:sub(1, #prefix) == prefix then
      return tag:sub(#prefix + 1), tag
    end
  end
end

return M
