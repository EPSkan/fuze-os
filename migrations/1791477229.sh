echo "Show the default picture where the Fuze logo was the desktop wallpaper"
for key in appearance.wallpaper appearance.wallpaper_dark; do
  value=$(fuze config get "$key")
  [[ -n $value ]] || fuze config reset "$key"
done
