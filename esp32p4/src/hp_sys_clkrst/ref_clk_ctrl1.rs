#[doc = "Register `REF_CLK_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REF_CLK_CTRL1` writer"]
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
    pub fn ref_120m_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn ref_80m_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn ref_20m_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn tm_400m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn tm_200m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn tm_100m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn ref_50m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn ref_25m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn tm_480m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn ref_240m_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn tm_240m_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn ref_120m_clk_div_num(&mut self) -> crate::FieldWriter<'_, REF_CLK_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, REF_CLK_CTRL1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn ref_80m_clk_div_num(&mut self) -> crate::FieldWriter<'_, REF_CLK_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, REF_CLK_CTRL1_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn ref_20m_clk_div_num(&mut self) -> crate::FieldWriter<'_, REF_CLK_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, REF_CLK_CTRL1_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn tm_400m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn tm_200m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn tm_100m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn ref_50m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL1_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn ref_25m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL1_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn tm_480m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL1_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn ref_240m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL1_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn tm_240m_clk_en(&mut self) -> crate::BitWriter<'_, REF_CLK_CTRL1_SPEC> {
        <crate::BitWriter<'_, REF_CLK_CTRL1_SPEC>>::new(self, 31)
    }
}
#[doc = "`REF_CLK_CTRL1` register"]
pub struct REF_CLK_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for REF_CLK_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x5817_0503;
}
