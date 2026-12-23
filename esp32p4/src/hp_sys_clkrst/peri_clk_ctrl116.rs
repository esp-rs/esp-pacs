#[doc = "Register `PERI_CLK_CTRL116` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL116` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GPSPI_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast   = 1,
    #[doc = "2: SDIO_PLL0_CLK."]
    SdioPll0 = 2,
    #[doc = "3: APLL_CLK."]
    Apll     = 3,
    #[doc = "4: SPLL_CLK (480 MHz)."]
    Spll     = 4,
}
impl From<GPSPI_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: GPSPI_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for GPSPI_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for GPSPI_CLK_SRC {}
impl crate::FieldReader<GPSPI_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<GPSPI_CLK_SRC> {
        match self.bits {
            0 => Some(GPSPI_CLK_SRC::Xtal),
            1 => Some(GPSPI_CLK_SRC::RcFast),
            2 => Some(GPSPI_CLK_SRC::SdioPll0),
            3 => Some(GPSPI_CLK_SRC::Apll),
            4 => Some(GPSPI_CLK_SRC::Spll),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == GPSPI_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == GPSPI_CLK_SRC::RcFast
    }
    #[doc = "SDIO_PLL0_CLK."]
    #[inline(always)]
    pub fn is_sdio_pll0(&self) -> bool {
        *self == GPSPI_CLK_SRC::SdioPll0
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == GPSPI_CLK_SRC::Apll
    }
    #[doc = "SPLL_CLK (480 MHz)."]
    #[inline(always)]
    pub fn is_spll(&self) -> bool {
        *self == GPSPI_CLK_SRC::Spll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, GPSPI_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(GPSPI_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(GPSPI_CLK_SRC::RcFast)
    }
    #[doc = "SDIO_PLL0_CLK."]
    #[inline(always)]
    pub fn sdio_pll0(self) -> &'a mut REG::W {
        self.variant(GPSPI_CLK_SRC::SdioPll0)
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(GPSPI_CLK_SRC::Apll)
    }
    #[doc = "SPLL_CLK (480 MHz)."]
    #[inline(always)]
    pub fn spll(self) -> &'a mut REG::W {
        self.variant(GPSPI_CLK_SRC::Spll)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_clk_src_sel(&self) -> crate::FieldReader<GPSPI_CLK_SRC> {
        <crate::FieldReader<GPSPI_CLK_SRC>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_hs_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:11 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_hs_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0xff) as u8)
    }
    #[doc = "Bits 12:19 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_mst_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_mst_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:23 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_clk_src_sel(&self) -> crate::FieldReader<GPSPI_CLK_SRC> {
        <crate::FieldReader<GPSPI_CLK_SRC>>::new(((self.bits >> 21) & 7) as u8)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_hs_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 3, GPSPI_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 3, GPSPI_CLK_SRC>>::new(self, 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_hs_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:11 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_hs_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 8>>::new(self, 4)
    }
    #[doc = "Bits 12:19 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_mst_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn gpspi2_mst_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC>>::new(self, 20)
    }
    #[doc = "Bits 21:23 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 3, GPSPI_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL116_SPEC, 3, GPSPI_CLK_SRC>>::new(self, 21)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn gpspi3_hs_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL116_SPEC>>::new(self, 24)
    }
}
#[doc = "`PERI_CLK_CTRL116` register"]
pub struct PERI_CLK_CTRL116_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL116_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0110_0008;
}
