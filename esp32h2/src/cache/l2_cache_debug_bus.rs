#[doc = "Register `L2_CACHE_DEBUG_BUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:31 - This is a constant place where we can write data to or read data from the tag/data memory on the specified cache."]
    #[inline(always)]
    pub fn l2_cache_debug_bus(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`L2_CACHE_DEBUG_BUS` register"]
pub struct L2_CACHE_DEBUG_BUS_SPEC;
unsafe impl crate::RegisterSpec for L2_CACHE_DEBUG_BUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x03a4;
}
