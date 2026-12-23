#[doc = "Register `PERI_CLK_CTRL01` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL01` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EMAC_TX_CLK_SRC {
    #[doc = "0: PAD_EMAC_TXRX_CLK."]
    TxrxPad = 0,
    #[doc = "1: PAD_EMAC_TX_CLK."]
    TxPad   = 1,
}
impl From<EMAC_TX_CLK_SRC> for bool {
    #[inline(always)]
    fn from(variant: EMAC_TX_CLK_SRC) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<EMAC_TX_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> EMAC_TX_CLK_SRC {
        match self.bits {
            false => EMAC_TX_CLK_SRC::TxrxPad,
            true => EMAC_TX_CLK_SRC::TxPad,
        }
    }
    #[doc = "PAD_EMAC_TXRX_CLK."]
    #[inline(always)]
    pub fn is_txrx_pad(&self) -> bool {
        *self == EMAC_TX_CLK_SRC::TxrxPad
    }
    #[doc = "PAD_EMAC_TX_CLK."]
    #[inline(always)]
    pub fn is_tx_pad(&self) -> bool {
        *self == EMAC_TX_CLK_SRC::TxPad
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, EMAC_TX_CLK_SRC>
where
    REG: crate::RegisterSpec,
{
    #[doc = "PAD_EMAC_TXRX_CLK."]
    #[inline(always)]
    pub fn txrx_pad(self) -> &'a mut REG::W {
        self.variant(EMAC_TX_CLK_SRC::TxrxPad)
    }
    #[doc = "PAD_EMAC_TX_CLK."]
    #[inline(always)]
    pub fn tx_pad(self) -> &'a mut REG::W {
        self.variant(EMAC_TX_CLK_SRC::TxPad)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EMAC_PTP_REF_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: PLL_F80M_CLK."]
    PllF80m = 1,
}
impl From<EMAC_PTP_REF_CLK_SRC> for bool {
    #[inline(always)]
    fn from(variant: EMAC_PTP_REF_CLK_SRC) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<EMAC_PTP_REF_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> EMAC_PTP_REF_CLK_SRC {
        match self.bits {
            false => EMAC_PTP_REF_CLK_SRC::Xtal,
            true => EMAC_PTP_REF_CLK_SRC::PllF80m,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == EMAC_PTP_REF_CLK_SRC::Xtal
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == EMAC_PTP_REF_CLK_SRC::PllF80m
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, EMAC_PTP_REF_CLK_SRC>
where
    REG: crate::RegisterSpec,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(EMAC_PTP_REF_CLK_SRC::Xtal)
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(EMAC_PTP_REF_CLK_SRC::PllF80m)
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
    pub fn emac_rx_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn emac_tx_clk_src_sel(&self) -> crate::BitReader<EMAC_TX_CLK_SRC> {
        <crate::BitReader<EMAC_TX_CLK_SRC>>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn emac_tx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:17 - Reserved"]
    #[inline(always)]
    pub fn emac_tx_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0xff) as u8)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn emac_ptp_ref_clk_src_sel(&self) -> crate::BitReader<EMAC_PTP_REF_CLK_SRC> {
        <crate::BitReader<EMAC_PTP_REF_CLK_SRC>>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn emac_ptp_ref_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn emac_unused0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn emac_unused1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn sdio_hs_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_src_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn emac_rx_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL01_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL01_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn emac_tx_clk_src_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC, EMAC_TX_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC, EMAC_TX_CLK_SRC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn emac_tx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:17 - Reserved"]
    #[inline(always)]
    pub fn emac_tx_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL01_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL01_SPEC, 8>>::new(self, 10)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn emac_ptp_ref_clk_src_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC, EMAC_PTP_REF_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC, EMAC_PTP_REF_CLK_SRC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn emac_ptp_ref_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Reserved"]
    #[inline(always)]
    pub fn emac_unused0_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Reserved"]
    #[inline(always)]
    pub fn emac_unused1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn sdio_hs_mode(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn sdio_ls_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL01_SPEC>>::new(self, 24)
    }
}
#[doc = "`PERI_CLK_CTRL01` register"]
pub struct PERI_CLK_CTRL01_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL01_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0401;
}
