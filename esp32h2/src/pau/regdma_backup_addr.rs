#[doc = "Register `REGDMA_BACKUP_ADDR` reader"]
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
    #[doc = "Bits 0:31 - backup addr reg"]
    #[inline(always)]
    pub fn backup_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`REGDMA_BACKUP_ADDR` register"]
pub struct REGDMA_BACKUP_ADDR_SPEC;
unsafe impl crate::RegisterSpec for REGDMA_BACKUP_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
