#[doc = "Register `L1_ICACHE2_PRELOAD_SIZE` reader"]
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
    #[doc = "Bits 0:13 - Those bits are used to configure the size of the first section of prelock on L1-ICache2, which should be used together with L1_ICACHE2_PRELOAD_ADDR_REG"]
    #[inline(always)]
    pub fn l1_icache2_preload_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
}
#[doc = "`L1_ICACHE2_PRELOAD_SIZE` register"]
pub struct L1_ICACHE2_PRELOAD_SIZE_SPEC;
unsafe impl crate::RegisterSpec for L1_ICACHE2_PRELOAD_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
