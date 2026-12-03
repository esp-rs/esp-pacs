#[doc = "Register `DBG_CLK_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DBG_CLK_CTRL1` writer"]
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch1_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch2_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch1_div_num(&mut self) -> crate::FieldWriter<'_, DBG_CLK_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, DBG_CLK_CTRL1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch2_div_num(&mut self) -> crate::FieldWriter<'_, DBG_CLK_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, DBG_CLK_CTRL1_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch0_en(&mut self) -> crate::BitWriter<'_, DBG_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, DBG_CLK_CTRL1_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch1_en(&mut self) -> crate::BitWriter<'_, DBG_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, DBG_CLK_CTRL1_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn dbg_ch2_en(&mut self) -> crate::BitWriter<'_, DBG_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, DBG_CLK_CTRL1_SPEC>>::new(self, 18)
    }
}
#[doc = "`DBG_CLK_CTRL1` register"]
pub struct DBG_CLK_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for DBG_CLK_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0303;
}
