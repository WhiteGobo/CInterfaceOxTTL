add_library(CInterfaceOxTTL_CHelperlib STATIC CInterfaceOxTTL_CHelperlib.c)

corrosion_import_crate(MANIFEST_PATH ./Cargo.toml)
corrosion_link_libraries(CInterfaceOxTTL
	CInterfaceOxTTL_CHelperlib
	CIriHelper
)
target_sources(CInterfaceOxTTL INTERFACE
        FILE_SET HEADERS
        BASE_DIRS include
	FILES
	include/CInterfaceOxTTL.h
)

corrosion_install(TARGETS CInterfaceOxTTL EXPORT CInterfaceOxTTLtargets)
