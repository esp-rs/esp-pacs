#[doc = "Register `DCDC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DCDC_CTRL` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dcdc_pre_up_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn dcdc_down_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn dcdc_ctrl_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn tx_dcdc_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dcdc_pre_up_delay(&mut self) -> crate::FieldWriter<'_, DCDC_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, DCDC_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn dcdc_down_delay(&mut self) -> crate::FieldWriter<'_, DCDC_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, DCDC_CTRL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn dcdc_ctrl_en(&mut self) -> crate::BitWriter<'_, DCDC_CTRL_SPEC> {
        <crate::BitWriter<'_, DCDC_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn tx_dcdc_up(&mut self) -> crate::BitWriter<'_, DCDC_CTRL_SPEC> {
        <crate::BitWriter<'_, DCDC_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`DCDC_CTRL` register"]
pub struct DCDC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DCDC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
