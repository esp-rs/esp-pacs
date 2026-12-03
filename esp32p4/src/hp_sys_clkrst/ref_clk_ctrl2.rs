#[doc = "Register `REF_CLK_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REF_CLK_CTRL2` writer"]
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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn ref_160m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn tm_160m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn ref_120m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn tm_120m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn ref_80m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn tm_80m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn tm_60m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn tm_48m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn ref_20m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn tm_20m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn ref_160m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn tm_160m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn ref_120m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn tm_120m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn ref_80m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn tm_80m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn tm_60m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn tm_48m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn ref_20m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn tm_20m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL2_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL2_SPEC>>::new(self, 9)
    }
}
#[doc = "`REF_CLK_CTRL2` register"]
pub struct REF_CLK_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for REF_CLK_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0115;
}
