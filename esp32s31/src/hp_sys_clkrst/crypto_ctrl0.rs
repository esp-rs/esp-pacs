#[doc = "Register `CRYPTO_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CRYPTO_CTRL0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CRYPTO_CLK_SRC_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast   = 1,
    #[doc = "2: PLL_F240M_CLK."]
    PllF240m = 2,
}
impl From<CRYPTO_CLK_SRC_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CRYPTO_CLK_SRC_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CRYPTO_CLK_SRC_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CRYPTO_CLK_SRC_SEL {}
impl crate::FieldReader<CRYPTO_CLK_SRC_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CRYPTO_CLK_SRC_SEL> {
        match self.bits {
            0 => Some(CRYPTO_CLK_SRC_SEL::Xtal),
            1 => Some(CRYPTO_CLK_SRC_SEL::RcFast),
            2 => Some(CRYPTO_CLK_SRC_SEL::PllF240m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CRYPTO_CLK_SRC_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CRYPTO_CLK_SRC_SEL::RcFast
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn is_pll_f240m(&self) -> bool {
        *self == CRYPTO_CLK_SRC_SEL::PllF240m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CRYPTO_CLK_SRC_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CRYPTO_CLK_SRC_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CRYPTO_CLK_SRC_SEL::RcFast)
    }
    #[doc = "PLL_F240M_CLK."]
    #[inline(always)]
    pub fn pll_f240m(self) -> &'a mut REG::W {
        self.variant(CRYPTO_CLK_SRC_SEL::PllF240m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn crypto_sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn crypto_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn crypto_sec_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn crypto_sec_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn crypto_aes_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn crypto_aes_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn crypto_sha_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn crypto_rsa_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn crypto_rsa_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn crypto_ds_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn crypto_ds_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn crypto_ecc_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn crypto_ecc_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn crypto_hmac_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn crypto_hmac_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn crypto_ecdsa_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - need_des"]
    #[inline(always)]
    pub fn crypto_ecdsa_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 20:21 - need_des"]
    #[inline(always)]
    pub fn crypto_clk_src_sel(&self) -> crate::FieldReader<CRYPTO_CLK_SRC_SEL> {
        <crate::FieldReader<CRYPTO_CLK_SRC_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn crypto_rma_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn crypto_rma_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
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
    pub fn crypto_sys_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn crypto_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn crypto_sec_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn crypto_sec_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn crypto_aes_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn crypto_aes_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn crypto_sha_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn crypto_sha_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn crypto_rsa_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn crypto_rsa_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn crypto_ds_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn crypto_ds_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn crypto_ecc_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn crypto_ecc_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn crypto_hmac_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn crypto_hmac_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn crypto_ecdsa_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - need_des"]
    #[inline(always)]
    pub fn crypto_ecdsa_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 17)
    }
    #[doc = "Bits 20:21 - need_des"]
    #[inline(always)]
    pub fn crypto_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, CRYPTO_CTRL0_SPEC, 2, CRYPTO_CLK_SRC_SEL> {
        <crate::FieldWriter<'_, CRYPTO_CTRL0_SPEC, 2, CRYPTO_CLK_SRC_SEL>>::new(self, 20)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn crypto_rma_clk_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn crypto_rma_rst_en(&mut self) -> crate::BitWriter<'_, CRYPTO_CTRL0_SPEC> {
        <crate::BitWriter<'_, CRYPTO_CTRL0_SPEC>>::new(self, 23)
    }
}
#[doc = "`CRYPTO_CTRL0` register"]
pub struct CRYPTO_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for CRYPTO_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0041_5555;
}
