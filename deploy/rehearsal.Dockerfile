# The empty machine deploy/rehearsal starts from: Ubuntu with systemd and the tools a host has.
# Nothing of karb. deploy/rehearsal builds it as karb-host-rehearsal when it is not there yet.
FROM ubuntu:24.04
RUN apt-get update && apt-get install -y --no-install-recommends \
	systemd systemd-sysv dbus ca-certificates curl git gpg gpg-agent iproute2 jq openssh-client procps python3 sqlite3 zstd
CMD ["/lib/systemd/systemd"]
