#[doc = "Register `PAD_COMP_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_COMP_CFG` writer"]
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
    #[doc = "Bits 0:2 - hys cfg singal"]
    #[inline(always)]
    pub fn pad_comp_hys(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - enable hys function,only works while pad comp mode = 0"]
    #[inline(always)]
    pub fn pad_comp_hys_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - internal vref cfg singal,0~2.3v step is 330mv"]
    #[inline(always)]
    pub fn pad_comp_dref(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - pad comp mode cfg 1:external pad 0:internal vref"]
    #[inline(always)]
    pub fn pad_comp_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - pad comp xpd"]
    #[inline(always)]
    pub fn pad_comp_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - hys cfg singal"]
    #[inline(always)]
    pub fn pad_comp_hys(&mut self) -> crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - enable hys function,only works while pad comp mode = 0"]
    #[inline(always)]
    pub fn pad_comp_hys_en(&mut self) -> crate::BitWriter<'_, PAD_COMP_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CFG_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:6 - internal vref cfg singal,0~2.3v step is 330mv"]
    #[inline(always)]
    pub fn pad_comp_dref(&mut self) -> crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bit 7 - pad comp mode cfg 1:external pad 0:internal vref"]
    #[inline(always)]
    pub fn pad_comp_mode(&mut self) -> crate::BitWriter<'_, PAD_COMP_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CFG_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - pad comp xpd"]
    #[inline(always)]
    pub fn pad_comp_xpd(&mut self) -> crate::BitWriter<'_, PAD_COMP_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CFG_SPEC>>::new(self, 8)
    }
}
#[doc = "`PAD_COMP_CFG` register"]
pub struct PAD_COMP_CFG_SPEC;
unsafe impl crate::RegisterSpec for PAD_COMP_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
