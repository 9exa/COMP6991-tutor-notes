from ctypes import *
import os


LIB_PATH = os.getcwd() + "/rlib.so"
c_functions = CDLL(LIB_PATH)

print("uh oh %d" % c_functions.call_rust_indirectly(5))
print("uh oh %d" % c_functions.call_rust_indirectly(5))
print("uh oh %d" % c_functions.call_rust_indirectly(5))