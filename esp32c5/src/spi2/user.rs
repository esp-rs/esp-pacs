#[doc = "Register `USER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USER` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable full-duplex communication. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn doutdin(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to enable QPI mode. \\\\ 0: Disable \\\\ 1: Enable \\\\ This configuration is applicable when the SPI controller works as master or slave. Can be configured in CONF state."]
    #[inline(always)]
    pub fn qpi_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Just for master mode. 1: spi controller is in OPI mode (all in 8-b-m). 0: others. Can be configured in CONF state."]
    #[inline(always)]
    pub fn opi_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to change the polarity of TSCK in slave transfer. \\\\ 0: TSCK = SPI_CK_I \\\\ 1: TSCK = !SPI_CK_I \\\\"]
    #[inline(always)]
    pub fn tsck_i_edge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to keep SPI CS low when SPI is in DONE state. \\\\ 0: Not keep low \\\\ 1: Keep low \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to enable SPI CS when SPI is in prepare (PREP) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_setup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to change the polarity of RSCK in slave transfer. \\\\ 0: RSCK = !SPI_CK_I \\\\ 1: RSCK = SPI_CK_I \\\\"]
    #[inline(always)]
    pub fn rsck_i_edge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures SPI clock mode together with SPI_CK_IDLE_EDGE. Can be configured in CONF state. For more information, see Section <a href=\"GP-SPI2 master clock control\">link</a>."]
    #[inline(always)]
    pub fn ck_out_edge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures whether or not to enable the 2-bit mode of read-data phase in write operations.\\\\ 0: Not enable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fwrite_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures whether or not to enable the 4-bit mode of read-data phase in write operations. \\\\ 0: Not enable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fwrite_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - In the write operations read-data phase apply 8 signals. Can be configured in CONF state."]
    #[inline(always)]
    pub fn fwrite_oct(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Configures whether or not to enable the CONF state for the next transaction (segment) in a configurable segmented transfer. \\\\ 0: this transfer will end after the current transaction (segment) is finished. Or this is not a configurable segmented transfer. \\\\ 1: this configurable segmented transfer will continue its next transaction (segment). \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_conf_nxt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 17 - Configures whether or not to enable 3-line half-duplex communication, where MOSI and MISO signals share the same pin.\\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn sio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 24 - Configures whether or not to enable high part mode, i.e., only access to high part of the buffers: SPI_W8_REG ~ SPI_W15_REG in read-data phase. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_miso_highpart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Configures whether or not to enable high part mode, i.e., only access to high part of the buffers: SPI_W8_REG ~ SPI_W15_REG in write-data phase. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_mosi_highpart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Configures whether or not to disable SPI clock in DUMMY state. \\\\ 0: Not disable \\\\ 1: Disable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_dummy_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Configures whether or not to enable the write-data (DOUT) state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_mosi(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Configures whether or not to enable the read-data (DIN) state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_miso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Configures whether or not to enable the DUMMY state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_dummy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Configures whether or not to enable the address (ADDR) state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_addr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Configures whether or not to enable the command (CMD) state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_command(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures whether or not to enable full-duplex communication. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn doutdin(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 3 - Configures whether or not to enable QPI mode. \\\\ 0: Disable \\\\ 1: Enable \\\\ This configuration is applicable when the SPI controller works as master or slave. Can be configured in CONF state."]
    #[inline(always)]
    pub fn qpi_mode(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 5 - Configures whether or not to change the polarity of TSCK in slave transfer. \\\\ 0: TSCK = SPI_CK_I \\\\ 1: TSCK = !SPI_CK_I \\\\"]
    #[inline(always)]
    pub fn tsck_i_edge(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to keep SPI CS low when SPI is in DONE state. \\\\ 0: Not keep low \\\\ 1: Keep low \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_hold(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to enable SPI CS when SPI is in prepare (PREP) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_setup(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to change the polarity of RSCK in slave transfer. \\\\ 0: RSCK = !SPI_CK_I \\\\ 1: RSCK = SPI_CK_I \\\\"]
    #[inline(always)]
    pub fn rsck_i_edge(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures SPI clock mode together with SPI_CK_IDLE_EDGE. Can be configured in CONF state. For more information, see Section <a href=\"GP-SPI2 master clock control\">link</a>."]
    #[inline(always)]
    pub fn ck_out_edge(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 12 - Configures whether or not to enable the 2-bit mode of read-data phase in write operations.\\\\ 0: Not enable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fwrite_dual(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether or not to enable the 4-bit mode of read-data phase in write operations. \\\\ 0: Not enable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fwrite_quad(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 15 - Configures whether or not to enable the CONF state for the next transaction (segment) in a configurable segmented transfer. \\\\ 0: this transfer will end after the current transaction (segment) is finished. Or this is not a configurable segmented transfer. \\\\ 1: this configurable segmented transfer will continue its next transaction (segment). \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_conf_nxt(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 17 - Configures whether or not to enable 3-line half-duplex communication, where MOSI and MISO signals share the same pin.\\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn sio(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 24 - Configures whether or not to enable high part mode, i.e., only access to high part of the buffers: SPI_W8_REG ~ SPI_W15_REG in read-data phase. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_miso_highpart(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Configures whether or not to enable high part mode, i.e., only access to high part of the buffers: SPI_W8_REG ~ SPI_W15_REG in write-data phase. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_mosi_highpart(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Configures whether or not to disable SPI clock in DUMMY state. \\\\ 0: Not disable \\\\ 1: Disable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_dummy_idle(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Configures whether or not to enable the write-data (DOUT) state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_mosi(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether or not to enable the read-data (DIN) state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_miso(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Configures whether or not to enable the DUMMY state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_dummy(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Configures whether or not to enable the address (ADDR) state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_addr(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether or not to enable the command (CMD) state of an operation. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_command(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 31)
    }
}
#[doc = "`USER` register"]
pub struct USER_SPEC;
unsafe impl crate::RegisterSpec for USER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000_00c0;
}
