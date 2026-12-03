#[doc = "Register `TM_CLK_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TM_CLK_CTRL0` writer"]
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
    pub fn tm_480m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn tm_240m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn tm_160m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn tm_120m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn tm_80m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn tm_60m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn tm_48m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn tm_20m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn tm_250m_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn tm_480m_clk_en(&mut self) -> crate::BitWriter<'_, TM_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, TM_CLK_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn tm_240m_clk_en(&mut self) -> crate::BitWriter<'_, TM_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, TM_CLK_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn tm_160m_clk_en(&mut self) -> crate::BitWriter<'_, TM_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, TM_CLK_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn tm_120m_clk_en(&mut self) -> crate::BitWriter<'_, TM_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, TM_CLK_CTRL0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn tm_80m_clk_en(&mut self) -> crate::BitWriter<'_, TM_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, TM_CLK_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn tm_60m_clk_en(&mut self) -> crate::BitWriter<'_, TM_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, TM_CLK_CTRL0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn tm_48m_clk_en(&mut self) -> crate::BitWriter<'_, TM_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, TM_CLK_CTRL0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn tm_20m_clk_en(&mut self) -> crate::BitWriter<'_, TM_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, TM_CLK_CTRL0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn tm_250m_clk_en(&mut self) -> crate::BitWriter<'_, TM_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, TM_CLK_CTRL0_SPEC>>::new(self, 8)
    }
}
#[doc = "`TM_CLK_CTRL0` register"]
pub struct TM_CLK_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for TM_CLK_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
