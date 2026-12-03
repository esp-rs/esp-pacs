#[doc = "Register `EDPI_TE_HW_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EDPI_TE_HW_CFG` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn hw_tear_effect_on(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn hw_tear_effect_gen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn hw_set_scan_line(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 16:31 - NA"]
    #[inline(always)]
    pub fn scan_line_parameter(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn hw_tear_effect_on(&mut self) -> crate::BitWriter<'_, EDPI_TE_HW_CFG_SPEC> {
        <crate::BitWriter<'_, EDPI_TE_HW_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn hw_tear_effect_gen(&mut self) -> crate::BitWriter<'_, EDPI_TE_HW_CFG_SPEC> {
        <crate::BitWriter<'_, EDPI_TE_HW_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn hw_set_scan_line(&mut self) -> crate::BitWriter<'_, EDPI_TE_HW_CFG_SPEC> {
        <crate::BitWriter<'_, EDPI_TE_HW_CFG_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 16:31 - NA"]
    #[inline(always)]
    pub fn scan_line_parameter(&mut self) -> crate::FieldWriter<'_, EDPI_TE_HW_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, EDPI_TE_HW_CFG_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`EDPI_TE_HW_CFG` register"]
pub struct EDPI_TE_HW_CFG_SPEC;
unsafe impl crate::RegisterSpec for EDPI_TE_HW_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
