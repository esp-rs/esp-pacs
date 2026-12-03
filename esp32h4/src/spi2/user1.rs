#[doc = "Register `USER1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USER1` writer"]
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
    #[doc = "Bits 0:7 - Configures the length of DUMMY state. Measurement unit: SPI_CLK clock cycles.\\\\ This value is (the expected cycle number - 1). Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_dummy_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 16 - Configures whether or not to end the SPI transfer when SPI RX AFIFO wfull error occurs in master full-/half-duplex transfers. \\\\ 0: Not end \\\\ 1: End \\\\"]
    #[inline(always)]
    pub fn mst_wfull_err_end_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:21 - Configures the length of prepare (PREP) state. Measurement unit: SPI_CLK clock cycles.\\\\ This value is equal to the expected cycles - 1. This field is used together with SPI_CS_SETUP. Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_setup_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bits 22:26 - Configures the delay cycles of CS pin. Measurement unit: SPI_CLK clock cycles. \\\\ This field is used together with SPI_CS_HOLD. Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_hold_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x1f) as u8)
    }
    #[doc = "Bits 27:31 - Configures the bit length in address state. This value is (expected bit number - 1). Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_addr_bitlen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the length of DUMMY state. Measurement unit: SPI_CLK clock cycles.\\\\ This value is (the expected cycle number - 1). Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_dummy_cyclelen(&mut self) -> crate::FieldWriter<'_, USER1_SPEC, 8> {
        <crate::FieldWriter<'_, USER1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 16 - Configures whether or not to end the SPI transfer when SPI RX AFIFO wfull error occurs in master full-/half-duplex transfers. \\\\ 0: Not end \\\\ 1: End \\\\"]
    #[inline(always)]
    pub fn mst_wfull_err_end_en(&mut self) -> crate::BitWriter<'_, USER1_SPEC> {
        <crate::BitWriter<'_, USER1_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:21 - Configures the length of prepare (PREP) state. Measurement unit: SPI_CLK clock cycles.\\\\ This value is equal to the expected cycles - 1. This field is used together with SPI_CS_SETUP. Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_setup_time(&mut self) -> crate::FieldWriter<'_, USER1_SPEC, 5> {
        <crate::FieldWriter<'_, USER1_SPEC, 5>>::new(self, 17)
    }
    #[doc = "Bits 22:26 - Configures the delay cycles of CS pin. Measurement unit: SPI_CLK clock cycles. \\\\ This field is used together with SPI_CS_HOLD. Can be configured in CONF state."]
    #[inline(always)]
    pub fn cs_hold_time(&mut self) -> crate::FieldWriter<'_, USER1_SPEC, 5> {
        <crate::FieldWriter<'_, USER1_SPEC, 5>>::new(self, 22)
    }
    #[doc = "Bits 27:31 - Configures the bit length in address state. This value is (expected bit number - 1). Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_addr_bitlen(&mut self) -> crate::FieldWriter<'_, USER1_SPEC, 5> {
        <crate::FieldWriter<'_, USER1_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`USER1` register"]
pub struct USER1_SPEC;
unsafe impl crate::RegisterSpec for USER1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xb841_0007;
}
