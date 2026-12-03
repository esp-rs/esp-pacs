#[doc = "Register `DC_PRELOAD_EVICT_CNT` reader"]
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
    #[doc = "Bits 0:15 - The bits are used to count the number of cache evictions by pre-load which include manual pre-load and conditional pre-load."]
    #[inline(always)]
    pub fn dc_preload_evict_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`DC_PRELOAD_EVICT_CNT` register"]
pub struct DC_PRELOAD_EVICT_CNT_SPEC;
unsafe impl crate::RegisterSpec for DC_PRELOAD_EVICT_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
