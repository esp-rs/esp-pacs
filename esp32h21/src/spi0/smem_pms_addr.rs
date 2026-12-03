#[doc = "Register `SMEM_PMS%s_ADDR` reader"]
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
    #[doc = "Bits 0:28 - SPI1 external RAM PMS section %s start address value"]
    #[inline(always)]
    pub fn s(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x1fff_ffff)
    }
}
#[doc = "`SMEM_PMS%s_ADDR` register"]
pub struct SMEM_PMS_ADDR_SPEC;
unsafe impl crate::RegisterSpec for SMEM_PMS_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
