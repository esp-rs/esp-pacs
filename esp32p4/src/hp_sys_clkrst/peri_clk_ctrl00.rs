#[doc = "Register `PERI_CLK_CTRL00` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL00` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FLASH_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal = 0,
    #[doc = "1: SPLL_CLK (480 MHz)."]
    Spll = 1,
    #[doc = "2: CPLL_CLK."]
    Cpll = 2,
}
impl From<FLASH_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: FLASH_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FLASH_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for FLASH_CLK_SRC {}
impl crate::FieldReader<FLASH_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FLASH_CLK_SRC> {
        match self.bits {
            0 => Some(FLASH_CLK_SRC::Xtal),
            1 => Some(FLASH_CLK_SRC::Spll),
            2 => Some(FLASH_CLK_SRC::Cpll),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == FLASH_CLK_SRC::Xtal
    }
    #[doc = "SPLL_CLK (480 MHz)."]
    #[inline(always)]
    pub fn is_spll(&self) -> bool {
        *self == FLASH_CLK_SRC::Spll
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn is_cpll(&self) -> bool {
        *self == FLASH_CLK_SRC::Cpll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, FLASH_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(FLASH_CLK_SRC::Xtal)
    }
    #[doc = "SPLL_CLK (480 MHz)."]
    #[inline(always)]
    pub fn spll(self) -> &'a mut REG::W {
        self.variant(FLASH_CLK_SRC::Spll)
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn cpll(self) -> &'a mut REG::W {
        self.variant(FLASH_CLK_SRC::Cpll)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PSRAM_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal = 0,
    #[doc = "1: MPLL_CLK."]
    Mpll = 1,
    #[doc = "2: SPLL_CLK (480 MHz)."]
    Spll = 2,
    #[doc = "3: CPLL_CLK."]
    Cpll = 3,
}
impl From<PSRAM_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: PSRAM_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PSRAM_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for PSRAM_CLK_SRC {}
impl crate::FieldReader<PSRAM_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PSRAM_CLK_SRC {
        match self.bits {
            0 => PSRAM_CLK_SRC::Xtal,
            1 => PSRAM_CLK_SRC::Mpll,
            2 => PSRAM_CLK_SRC::Spll,
            3 => PSRAM_CLK_SRC::Cpll,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == PSRAM_CLK_SRC::Xtal
    }
    #[doc = "MPLL_CLK."]
    #[inline(always)]
    pub fn is_mpll(&self) -> bool {
        *self == PSRAM_CLK_SRC::Mpll
    }
    #[doc = "SPLL_CLK (480 MHz)."]
    #[inline(always)]
    pub fn is_spll(&self) -> bool {
        *self == PSRAM_CLK_SRC::Spll
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn is_cpll(&self) -> bool {
        *self == PSRAM_CLK_SRC::Cpll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, PSRAM_CLK_SRC, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(PSRAM_CLK_SRC::Xtal)
    }
    #[doc = "MPLL_CLK."]
    #[inline(always)]
    pub fn mpll(self) -> &'a mut REG::W {
        self.variant(PSRAM_CLK_SRC::Mpll)
    }
    #[doc = "SPLL_CLK (480 MHz)."]
    #[inline(always)]
    pub fn spll(self) -> &'a mut REG::W {
        self.variant(PSRAM_CLK_SRC::Spll)
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn cpll(self) -> &'a mut REG::W {
        self.variant(PSRAM_CLK_SRC::Cpll)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EMAC_RMII_CLK_SRC {
    #[doc = "0: PAD_EMAC_TXRX_CLK."]
    TxrxPad = 0,
    #[doc = "1: PAD_EMAC_RX_CLK."]
    RxPad   = 1,
    #[doc = "2: PAD_EMAC_TX_CLK."]
    TxPad   = 2,
}
impl From<EMAC_RMII_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: EMAC_RMII_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for EMAC_RMII_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for EMAC_RMII_CLK_SRC {}
impl crate::FieldReader<EMAC_RMII_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<EMAC_RMII_CLK_SRC> {
        match self.bits {
            0 => Some(EMAC_RMII_CLK_SRC::TxrxPad),
            1 => Some(EMAC_RMII_CLK_SRC::RxPad),
            2 => Some(EMAC_RMII_CLK_SRC::TxPad),
            _ => None,
        }
    }
    #[doc = "PAD_EMAC_TXRX_CLK."]
    #[inline(always)]
    pub fn is_txrx_pad(&self) -> bool {
        *self == EMAC_RMII_CLK_SRC::TxrxPad
    }
    #[doc = "PAD_EMAC_RX_CLK."]
    #[inline(always)]
    pub fn is_rx_pad(&self) -> bool {
        *self == EMAC_RMII_CLK_SRC::RxPad
    }
    #[doc = "PAD_EMAC_TX_CLK."]
    #[inline(always)]
    pub fn is_tx_pad(&self) -> bool {
        *self == EMAC_RMII_CLK_SRC::TxPad
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, EMAC_RMII_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "PAD_EMAC_TXRX_CLK."]
    #[inline(always)]
    pub fn txrx_pad(self) -> &'a mut REG::W {
        self.variant(EMAC_RMII_CLK_SRC::TxrxPad)
    }
    #[doc = "PAD_EMAC_RX_CLK."]
    #[inline(always)]
    pub fn rx_pad(self) -> &'a mut REG::W {
        self.variant(EMAC_RMII_CLK_SRC::RxPad)
    }
    #[doc = "PAD_EMAC_TX_CLK."]
    #[inline(always)]
    pub fn tx_pad(self) -> &'a mut REG::W {
        self.variant(EMAC_RMII_CLK_SRC::TxPad)
    }
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EMAC_RX_CLK_SRC {
    #[doc = "0: PAD_EMAC_TXRX_CLK."]
    TxrxPad = 0,
    #[doc = "1: PAD_EMAC_RX_CLK."]
    RxPad   = 1,
}
impl From<EMAC_RX_CLK_SRC> for bool {
    #[inline(always)]
    fn from(variant: EMAC_RX_CLK_SRC) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<EMAC_RX_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> EMAC_RX_CLK_SRC {
        match self.bits {
            false => EMAC_RX_CLK_SRC::TxrxPad,
            true => EMAC_RX_CLK_SRC::RxPad,
        }
    }
    #[doc = "PAD_EMAC_TXRX_CLK."]
    #[inline(always)]
    pub fn is_txrx_pad(&self) -> bool {
        *self == EMAC_RX_CLK_SRC::TxrxPad
    }
    #[doc = "PAD_EMAC_RX_CLK."]
    #[inline(always)]
    pub fn is_rx_pad(&self) -> bool {
        *self == EMAC_RX_CLK_SRC::RxPad
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, EMAC_RX_CLK_SRC>
where
    REG: crate::RegisterSpec,
{
    #[doc = "PAD_EMAC_TXRX_CLK."]
    #[inline(always)]
    pub fn txrx_pad(self) -> &'a mut REG::W {
        self.variant(EMAC_RX_CLK_SRC::TxrxPad)
    }
    #[doc = "PAD_EMAC_RX_CLK."]
    #[inline(always)]
    pub fn rx_pad(self) -> &'a mut REG::W {
        self.variant(EMAC_RX_CLK_SRC::RxPad)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn flash_clk_src_sel(&self) -> crate::FieldReader<FLASH_CLK_SRC> {
        <crate::FieldReader<FLASH_CLK_SRC>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn flash_pll_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn flash_core_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:11 - Reserved"]
    #[inline(always)]
    pub fn flash_core_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0xff) as u8)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn psram_clk_src_sel(&self) -> crate::FieldReader<PSRAM_CLK_SRC> {
        <crate::FieldReader<PSRAM_CLK_SRC>>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn psram_pll_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn psram_core_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn psram_core_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn pad_emac_ref_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn emac_rmii_clk_src_sel(&self) -> crate::FieldReader<EMAC_RMII_CLK_SRC> {
        <crate::FieldReader<EMAC_RMII_CLK_SRC>>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn emac_rmii_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn emac_rx_clk_src_sel(&self) -> crate::BitReader<EMAC_RX_CLK_SRC> {
        <crate::BitReader<EMAC_RX_CLK_SRC>>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn emac_rx_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1 - Reserved"]
    #[inline(always)]
    pub fn flash_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2, FLASH_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2, FLASH_CLK_SRC>>::new(self, 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn flash_pll_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn flash_core_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:11 - Reserved"]
    #[inline(always)]
    pub fn flash_core_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 8>>::new(self, 4)
    }
    #[doc = "Bits 12:13 - Reserved"]
    #[inline(always)]
    pub fn psram_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2, PSRAM_CLK_SRC, crate::Safe> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2, PSRAM_CLK_SRC, crate::Safe>>::new(self, 12)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn psram_pll_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn psram_core_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn psram_core_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - Reserved"]
    #[inline(always)]
    pub fn pad_emac_ref_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:26 - Reserved"]
    #[inline(always)]
    pub fn emac_rmii_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2, EMAC_RMII_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL00_SPEC, 2, EMAC_RMII_CLK_SRC>>::new(self, 25)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn emac_rmii_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn emac_rx_clk_src_sel(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC, EMAC_RX_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC, EMAC_RX_CLK_SRC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reserved"]
    #[inline(always)]
    pub fn emac_rx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL00_SPEC>>::new(self, 29)
    }
}
#[doc = "`PERI_CLK_CTRL00` register"]
pub struct PERI_CLK_CTRL00_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL00_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc03c;
}
