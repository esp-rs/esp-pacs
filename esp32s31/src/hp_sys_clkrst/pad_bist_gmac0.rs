#[doc = "Register `PAD_BIST_GMAC0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_BIST_GMAC0` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn out_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn out_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:5 - need_des"]
    #[inline(always)]
    pub fn out_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x0f) as u8)
    }
    #[doc = "Bits 6:8 - need_des"]
    #[inline(always)]
    pub fn in_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn in_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn out_clk_sel(&mut self) -> crate::BitWriter<'_, PAD_BIST_GMAC0_SPEC> {
        <crate::BitWriter<'_, PAD_BIST_GMAC0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn out_clk_en(&mut self) -> crate::BitWriter<'_, PAD_BIST_GMAC0_SPEC> {
        <crate::BitWriter<'_, PAD_BIST_GMAC0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:5 - need_des"]
    #[inline(always)]
    pub fn out_clk_div_num(&mut self) -> crate::FieldWriter<'_, PAD_BIST_GMAC0_SPEC, 4> {
        <crate::FieldWriter<'_, PAD_BIST_GMAC0_SPEC, 4>>::new(self, 2)
    }
    #[doc = "Bits 6:8 - need_des"]
    #[inline(always)]
    pub fn in_clk_sel(&mut self) -> crate::FieldWriter<'_, PAD_BIST_GMAC0_SPEC, 3> {
        <crate::FieldWriter<'_, PAD_BIST_GMAC0_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn in_clk_en(&mut self) -> crate::BitWriter<'_, PAD_BIST_GMAC0_SPEC> {
        <crate::BitWriter<'_, PAD_BIST_GMAC0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn rst_en(&mut self) -> crate::BitWriter<'_, PAD_BIST_GMAC0_SPEC> {
        <crate::BitWriter<'_, PAD_BIST_GMAC0_SPEC>>::new(self, 10)
    }
}
#[doc = "`PAD_BIST_GMAC0` register"]
pub struct PAD_BIST_GMAC0_SPEC;
unsafe impl crate::RegisterSpec for PAD_BIST_GMAC0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
