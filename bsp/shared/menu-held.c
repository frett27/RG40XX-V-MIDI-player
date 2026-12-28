/* Exit 0 if Menu is held.
 * RG40XX V: BTN_MODE. R36S: BTN_TRIGGER_HAPPY5.
 * Only a device that actually has that key is trusted: another input
 * device can answer EVIOCGKEY with unrelated bits.
 */
#include <fcntl.h>
#include <linux/input.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <unistd.h>

static int bit_set(const unsigned char *bits, int code)
{
	return bits[code / 8] & (1 << (code % 8));
}

static int menu_on(const char *path)
{
	int fd = open(path, O_RDONLY);
	unsigned char keys[(KEY_MAX / 8) + 1];
	unsigned char down[(KEY_MAX / 8) + 1];
	int held = 0;

	if (fd < 0)
		return 0;
	memset(keys, 0, sizeof keys);
	memset(down, 0, sizeof down);
	if (ioctl(fd, EVIOCGBIT(EV_KEY, sizeof keys), keys) < 0 ||
	    ioctl(fd, EVIOCGKEY(sizeof down), down) < 0) {
		close(fd);
		return 0;
	}
	close(fd);
	if (bit_set(keys, BTN_MODE) && bit_set(down, BTN_MODE))
		held = 1;
	if (bit_set(keys, BTN_TRIGGER_HAPPY5) && bit_set(down, BTN_TRIGGER_HAPPY5))
		held = 1;
	return held;
}

int main(void)
{
	char path[64];
	int i;

	for (i = 0; i < 32; i++) {
		snprintf(path, sizeof path, "/dev/input/event%d", i);
		if (menu_on(path))
			return 0;
	}
	return 1;
}
