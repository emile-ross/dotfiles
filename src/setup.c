#include "header.h"

#include "programs.h"

void install_config(program_conf_type config);

int main(int argc, char *argv[])
{
	printf("HI");
	pre_startup();

	if (argc > 1)
	{
		parse_arguments(argc, argv);
	}

	install_config(bpytop);
	return 0;

	return 0;
}
