#[doc = "Register `PERI_CLK_CTRL25` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL25` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CRYPTO_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast   = 1,
    #[doc = "2: PLL_F240M_CLK."]
    PllF240m = 2,
    #[doc = "3: PLL_F160M_CLK."]
    PllF160m = 3,
}
impl From<CRYPTO_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: CRYPTO_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CRYPTO_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for CRYPTO_CLK_SRC {}
impl crate::FieldReader<CRYPTO_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CRYPTO_CLK_SRC {
        match self.bits {
            0 => CRYPTO_CLK_SRC::Xtal,
            1 => CRYPTO_CLK_SRC::RcFast,
            2 => CRYPTO_CLK_SRC::PllF240m,
            3 => CRYPTO_CLK_SRC::PllF160m,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CRYPTO_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CRYPTO_CLK_SRC::RcFast
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn is_pll_f240m(&self) -> bool {
        *self == CRYPTO_CLK_SRC::PllF240m
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == CRYPTO_CLK_SRC::PllF160m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CRYPTO_CLK_SRC, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CRYPTO_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CRYPTO_CLK_SRC::RcFast)
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn pll_f240m(self) -> &'a mut REG::W {
        self.variant(CRYPTO_CLK_SRC::PllF240m)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(CRYPTO_CLK_SRC::PllF160m)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ISP_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: PLL_F240M_CLK."]
    PllF240m = 1,
    #[doc = "2: PLL_F160M_CLK."]
    PllF160m = 2,
}
impl From<ISP_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: ISP_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ISP_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for ISP_CLK_SRC {}
impl crate::FieldReader<ISP_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<ISP_CLK_SRC> {
        match self.bits {
            0 => Some(ISP_CLK_SRC::Xtal),
            1 => Some(ISP_CLK_SRC::PllF240m),
            2 => Some(ISP_CLK_SRC::PllF160m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == ISP_CLK_SRC::Xtal
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn is_pll_f240m(&self) -> bool {
        *self == ISP_CLK_SRC::PllF240m
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == ISP_CLK_SRC::PllF160m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, ISP_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(ISP_CLK_SRC::Xtal)
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn pll_f240m(self) -> &'a mut REG::W {
        self.variant(ISP_CLK_SRC::PllF240m)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(ISP_CLK_SRC::PllF160m)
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
    pub fn pvt_peri_group_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group2_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group3_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group4_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn crypto_clk_src_sel(&self) -> crate::FieldReader<CRYPTO_CLK_SRC> {
        <crate::FieldReader<CRYPTO_CLK_SRC>>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn crypto_aes_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn crypto_ds_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn crypto_ecc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn crypto_hmac_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn crypto_rsa_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn crypto_sec_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn crypto_ecdsa_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn crypto_km_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_src_sel(&self) -> crate::FieldReader<ISP_CLK_SRC> {
        <crate::FieldReader<ISP_CLK_SRC>>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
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
    pub fn pvt_peri_group_clk_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group2_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group3_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn pvt_peri_group4_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn crypto_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 2, CRYPTO_CLK_SRC, crate::Safe> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 2, CRYPTO_CLK_SRC, crate::Safe>>::new(
            self, 12,
        )
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn crypto_aes_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn crypto_ds_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Reserved"]
    #[inline(always)]
    pub fn crypto_ecc_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Reserved"]
    #[inline(always)]
    pub fn crypto_hmac_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn crypto_rsa_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn crypto_sec_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn crypto_ecdsa_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn crypto_km_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:24 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 2, ISP_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL25_SPEC, 2, ISP_CLK_SRC>>::new(self, 23)
    }
    #[doc = "Bit 25 - Reserved"]
    #[inline(always)]
    pub fn isp_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL25_SPEC>>::new(self, 25)
    }
}
#[doc = "`PERI_CLK_CTRL25` register"]
pub struct PERI_CLK_CTRL25_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL25_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x007f_c000;
}
