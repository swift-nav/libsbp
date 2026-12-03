find_package(Threads)
set(TEST_LIBS ${TEST_LIBS} gtest_main Threads::Threads swiftnav::sbp)

# Check needs to be linked against Librt on Linux
if (${CMAKE_SYSTEM_NAME} STREQUAL "Linux")
  set(TEST_LIBS ${TEST_LIBS} rt)
endif(${CMAKE_SYSTEM_NAME} STREQUAL "Linux")

FILE(GLOB generated_c_sources auto*.cc)

set(TEST_INCLUDES ${PROJECT_SOURCE_DIR}/include/libsbp)

if(APPLE)
  # Some libraries are available in non-standard places on apple.
  # Only add these paths if they exist (for local development with Homebrew).
  if(EXISTS /usr/local/include)
    list(APPEND TEST_INCLUDES /usr/local/include)
  endif()

  # This is not a great way of doing this, but the proper cmake function
  # target_link_directories() was introduced in version 3.13 and we need to support
  # older versions for the moment. We can use target_link_libraries to pass arbitrary
  # linker flags, making sure that this instance is well protected and only applies
  # to a single platform. Don't use the extant link_directories() function since
  # that leaks the path to other targets.
  if(EXISTS /usr/local/lib)
    list(APPEND TEST_INCLUDES "-L/usr/local/lib")
  endif()
endif()

swift_add_test(test-libsbp
  UNIT_TEST
  SRCS
    test_edc.cc
    test_sbp.cc
    test_sbp_framing.cc
    test_bitfield_macros.cc
    test_utils.cc
    ${generated_c_sources}
  INCLUDE
    ${TEST_INCLUDES}
  LINK
    ${TEST_LIBS}
  )
swift_set_language_standards(test-libsbp)
swift_set_compile_options(test-libsbp
  REMOVE
    -Wdisabled-optimization
)

add_subdirectory(cpp)
add_subdirectory(string)

