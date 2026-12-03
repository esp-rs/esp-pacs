#[doc = "Register `MISC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MISC` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to disable SPI_CS0 pin.\\\\ 0: SPI_CS0 signal is from/to SPI_CS0 pin.\\\\ 1: Disable SPI_CS0 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs0_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to disable SPI_CS1 pin.\\\\ 0: SPI_CS1 signal is from/to SPI_CS1 pin.\\\\ 1: Disable SPI_CS1 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs1_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to disable SPI_CS2 pin.\\\\ 0: SPI_CS2 signal is from/to SPI_CS2 pin.\\\\ 1: Disable SPI_CS2 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs2_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to disable SPI_CS3 pin.\\\\ 0: SPI_CS3 signal is from/to SPI_CS3 pin.\\\\ 1: Disable SPI_CS3 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs3_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to disable SPI_CS4 pin.\\\\ 0: SPI_CS4 signal is from/to SPI_CS4 pin.\\\\ 1: Disable SPI_CS4 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs4_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to disable SPI_CS5 pin.\\\\ 0: SPI_CS5 signal is from/to SPI_CS5 pin.\\\\ 1: Disable SPI_CS5 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs5_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to disable SPI_CLK output.\\\\ 0: Enable\\\\ 1: Disable\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn ck_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:12 - Configures the polarity of SPI_CS7 (7 = 0-5) line in master transfer.\\\\ 0: SPI_CS7 is low active.\\\\ 1: SPI_CS7 is high active.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn master_cs_pol(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x3f) as u8)
    }
    #[doc = "Bit 16 - 1: SPI master DTR mode is applied to SPI clk, data and spi_dqs. 0: SPI master DTR mode is only applied to spi_dqs. This bit should be used with bit 17/18/19."]
    #[inline(always)]
    pub fn clk_data_dtr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - 1: SPI clk and data of SPI_DOUT and SPI_DIN state are in DTR mode, including master 1/2/4/8-bm. 0: SPI clk and data of SPI_DOUT and SPI_DIN state are in STR mode. Can be configured in CONF state."]
    #[inline(always)]
    pub fn data_dtr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - 1: SPI clk and data of SPI_SEND_ADDR state are in DTR mode, including master 1/2/4/8-bm. 0: SPI clk and data of SPI_SEND_ADDR state are in STR mode. Can be configured in CONF state."]
    #[inline(always)]
    pub fn addr_dtr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - 1: SPI clk and data of SPI_SEND_CMD state are in DTR mode, including master 1/2/4/8-bm. 0: SPI clk and data of SPI_SEND_CMD state are in STR mode. Can be configured in CONF state."]
    #[inline(always)]
    pub fn cmd_dtr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 23 - Configures whether or not invert SPI slave input CS polarity.\\\\ 0: Not change\\\\ 1: Invert\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn slave_cs_pol(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - The default value of spi_dqs. Can be configured in CONF state."]
    #[inline(always)]
    pub fn dqs_idle_edge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures the level of SPI_CLK line when GP-SPI2 is in idle.\\\\ 0: Low\\\\ 1: High\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn ck_idle_edge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Configures whether or not to keep the SPI_CS line low.\\\\ 0: Not keep low\\\\ 1: Keep low\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_keep_active(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 1: SPI quad input swap enable, swap FSPID with FSPIQ, swap FSPIWP with FSPIHD. 0: spi quad input swap disable. Can be configured in CONF state."]
    #[inline(always)]
    pub fn quad_din_pin_swap(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures whether or not to disable SPI_CS0 pin.\\\\ 0: SPI_CS0 signal is from/to SPI_CS0 pin.\\\\ 1: Disable SPI_CS0 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs0_dis(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to disable SPI_CS1 pin.\\\\ 0: SPI_CS1 signal is from/to SPI_CS1 pin.\\\\ 1: Disable SPI_CS1 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs1_dis(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to disable SPI_CS2 pin.\\\\ 0: SPI_CS2 signal is from/to SPI_CS2 pin.\\\\ 1: Disable SPI_CS2 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs2_dis(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to disable SPI_CS3 pin.\\\\ 0: SPI_CS3 signal is from/to SPI_CS3 pin.\\\\ 1: Disable SPI_CS3 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs3_dis(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to disable SPI_CS4 pin.\\\\ 0: SPI_CS4 signal is from/to SPI_CS4 pin.\\\\ 1: Disable SPI_CS4 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs4_dis(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to disable SPI_CS5 pin.\\\\ 0: SPI_CS5 signal is from/to SPI_CS5 pin.\\\\ 1: Disable SPI_CS5 pin.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs5_dis(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to disable SPI_CLK output.\\\\ 0: Enable\\\\ 1: Disable\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn ck_dis(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:12 - Configures the polarity of SPI_CS7 (7 = 0-5) line in master transfer.\\\\ 0: SPI_CS7 is low active.\\\\ 1: SPI_CS7 is high active.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn master_cs_pol(&mut self) -> crate::FieldWriter<'_, MISC_SPEC, 6> {
        <crate::FieldWriter<'_, MISC_SPEC, 6>>::new(self, 7)
    }
    #[doc = "Bit 23 - Configures whether or not invert SPI slave input CS polarity.\\\\ 0: Not change\\\\ 1: Invert\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn slave_cs_pol(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 29 - Configures the level of SPI_CLK line when GP-SPI2 is in idle.\\\\ 0: Low\\\\ 1: High\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn ck_idle_edge(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures whether or not to keep the SPI_CS line low.\\\\ 0: Not keep low\\\\ 1: Keep low\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_keep_active(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 1: SPI quad input swap enable, swap FSPID with FSPIQ, swap FSPIWP with FSPIHD. 0: spi quad input swap disable. Can be configured in CONF state."]
    #[inline(always)]
    pub fn quad_din_pin_swap(&mut self) -> crate::BitWriter<'_, MISC_SPEC> {
        <crate::BitWriter<'_, MISC_SPEC>>::new(self, 31)
    }
}
#[doc = "`MISC` register"]
pub struct MISC_SPEC;
unsafe impl crate::RegisterSpec for MISC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3e;
}
