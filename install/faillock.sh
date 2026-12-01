# Login lockout: Arch locks an account for 10 minutes after 3 wrong passwords, harsh on a desktop
# where the typist is the owner. 10 tries then 2 minutes still stops guessing. Idempotent.
# shellcheck source=rootfs/usr/share/fuze/i18n.sh
source "${FUZE_PATH:?}/i18n.sh"
fuze_tr "Lock an account after 10 wrong passwords, for 2 minutes"
conf=/etc/security/faillock.conf
for setting in "deny = 10" "unlock_time = 120"; do
  name=${setting%% *}
  if grep -qE "^#? *$name *=" "$conf"; then
    sed -i -E "s/^#? *$name *=.*/$setting/" "$conf"
  else
    echo "$setting" >>"$conf"
  fi
done
