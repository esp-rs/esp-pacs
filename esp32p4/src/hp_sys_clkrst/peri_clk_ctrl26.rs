#[doc = "Register `PERI_CLK_CTRL26` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL26` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IOMUX_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: PLL_F80M_CLK."]
    PllF80m = 1,
}
impl From<IOMUX_CLK_SRC> for bool {
    #[inline(always)]
    fn from(variant: IOMUX_CLK_SRC) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<IOMUX_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> IOMUX_CLK_SRC {
        match self.bits {
            false => IOMUX_CLK_SRC::Xtal,
            true => IOMUX_CLK_SRC::PllF80m,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == IOMUX_CLK_SRC::Xtal
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == IOMUX_CLK_SRC::PllF80m
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, IOMUX_CLK_SRC>
where
    REG: crate::RegisterSpec,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(IOMUX_CLK_SRC::Xtal)
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(IOMUX_CLK_SRC::PllF80m)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum H264CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: PLL_F240M_CLK."]
    PllF240m = 1,
}
impl From<H264CLK_SRC> for bool {
    #[inline(always)]
    fn from(variant: H264CLK_SRC) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<H264CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> H264CLK_SRC {
        match self.bits {
            false => H264CLK_SRC::Xtal,
            true => H264CLK_SRC::PllF240m,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == H264CLK_SRC::Xtal
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn is_pll_f240m(&self) -> bool {
        *self == H264CLK_SRC::PllF240m
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, H264CLK_SRC>
where
    REG: crate::RegisterSpec,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(H264CLK_SRC::Xtal)
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn pll_f240m(self) -> &'a mut REG::W {
        self.variant(H264CLK_SRC::PllF240m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_src_sel(&self) -> crate::BitReader<IOMUX_CLK_SRC> {
        <crate::BitReader<IOMUX_CLK_SRC>>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:17 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0xff) as u8)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_src_sel(&self) -> crate::BitReader<H264CLK_SRC> {
        <crate::BitReader<H264CLK_SRC>>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:27 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0xff) as u8)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn padbist_rx_clk_src_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn padbist_rx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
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
    pub fn isp_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_src_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC, IOMUX_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC, IOMUX_CLK_SRC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:17 - Reserved"]
    #[inline(always)]
    pub fn iomux_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8>>::new(self, 10)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC, H264CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC, H264CLK_SRC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 19)
    }
    #[doc = "Bits 20:27 - Reserved"]
    #[inline(always)]
    pub fn h264_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL26_SPEC, 8>>::new(self, 20)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn padbist_rx_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn padbist_rx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL26_SPEC>>::new(self, 29)
    }
}
#[doc = "`PERI_CLK_CTRL26` register"]
pub struct PERI_CLK_CTRL26_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL26_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200;
}
