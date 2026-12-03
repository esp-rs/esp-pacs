#[doc = "Register `HP_CPUPERI1_0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_CPUPERI1_0` writer"]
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
    #[doc = "Bit 1 - Represents whether the hp_cpuperi1 pms has been triggered.\\\\ 0: No triggered\\\\ 1: Has been triggered\\\\"]
    #[inline(always)]
    pub fn hp_cpuperi1_pms_exception_det(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:7 - Represents the master id when hp_cpuperi1 pms has been triggered.\\\\"]
    #[inline(always)]
    pub fn hp_cpuperi1_pms_exception_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x3f) as u8)
    }
    #[doc = "Bits 8:9 - Represents the security mode when hp_cpuperi1 pms has been triggered.\\\\"]
    #[inline(always)]
    pub fn hp_cpuperi1_pms_exception_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to clear hp_cpuperi1 peri_pms_record_reg.\\\\ 0: No clear\\\\ 1: Clear peri_pms_record_reg\\\\"]
    #[inline(always)]
    pub fn hp_cpuperi1_pms_exception_clr(&mut self) -> crate::BitWriter<'_, HP_CPUPERI1_0_SPEC> {
        <crate::BitWriter<'_, HP_CPUPERI1_0_SPEC>>::new(self, 0)
    }
}
#[doc = "`HP_CPUPERI1_0` register"]
pub struct HP_CPUPERI1_0_SPEC;
unsafe impl crate::RegisterSpec for HP_CPUPERI1_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
