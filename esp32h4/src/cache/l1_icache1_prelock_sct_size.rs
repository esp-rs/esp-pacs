#[doc = "Register `L1_ICACHE1_PRELOCK_SCT_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_ICACHE1_PRELOCK_SCT_SIZE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:13 - Those bits are used to configure the size of the first section of prelock on L1-ICache1, which should be used together with L1_ICACHE1_PRELOCK_SCT0_ADDR_REG"]
    #[inline(always)]
    pub fn l1_icache1_prelock_sct0_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 16:29 - Those bits are used to configure the size of the second section of prelock on L1-ICache1, which should be used together with L1_ICACHE1_PRELOCK_SCT1_ADDR_REG"]
    #[inline(always)]
    pub fn l1_icache1_prelock_sct1_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - Those bits are used to configure the size of the first section of prelock on L1-ICache1, which should be used together with L1_ICACHE1_PRELOCK_SCT0_ADDR_REG"]
    #[inline(always)]
    pub fn l1_icache1_prelock_sct0_size(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_ICACHE1_PRELOCK_SCT_SIZE_SPEC, 14, u16> {
        <crate::FieldWriter<'_, L1_ICACHE1_PRELOCK_SCT_SIZE_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:29 - Those bits are used to configure the size of the second section of prelock on L1-ICache1, which should be used together with L1_ICACHE1_PRELOCK_SCT1_ADDR_REG"]
    #[inline(always)]
    pub fn l1_icache1_prelock_sct1_size(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_ICACHE1_PRELOCK_SCT_SIZE_SPEC, 14, u16> {
        <crate::FieldWriter<'_, L1_ICACHE1_PRELOCK_SCT_SIZE_SPEC, 14, u16>>::new(self, 16)
    }
}
#[doc = "`L1_ICACHE1_PRELOCK_SCT_SIZE` register"]
pub struct L1_ICACHE1_PRELOCK_SCT_SIZE_SPEC;
unsafe impl crate::RegisterSpec for L1_ICACHE1_PRELOCK_SCT_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3fff_3fff;
}
