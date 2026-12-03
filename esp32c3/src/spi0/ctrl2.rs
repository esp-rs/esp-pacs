#[doc = "Register `CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL2` writer"]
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
    #[doc = "Bits 0:4 - (cycles-1) of prepare phase by spi clock this bits are combined with spi_mem_cs_setup bit."]
    #[inline(always)]
    pub fn cs_setup_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - Spi cs signal is delayed to inactive by spi clock this bits are combined with spi_mem_cs_hold bit."]
    #[inline(always)]
    pub fn cs_hold_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 25:30 - These bits are used to set the minimum CS high time tSHSL between SPI burst transfer when accesses to flash. tSHSL is (SPI_MEM_CS_HOLD_DELAY\\[5:0\\] + 1) MSPI core clock cycles."]
    #[inline(always)]
    pub fn cs_hold_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - (cycles-1) of prepare phase by spi clock this bits are combined with spi_mem_cs_setup bit."]
    #[inline(always)]
    pub fn cs_setup_time(&mut self) -> crate::FieldWriter<'_, CTRL2_SPEC, 5> {
        <crate::FieldWriter<'_, CTRL2_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:9 - Spi cs signal is delayed to inactive by spi clock this bits are combined with spi_mem_cs_hold bit."]
    #[inline(always)]
    pub fn cs_hold_time(&mut self) -> crate::FieldWriter<'_, CTRL2_SPEC, 5> {
        <crate::FieldWriter<'_, CTRL2_SPEC, 5>>::new(self, 5)
    }
    #[doc = "Bits 25:30 - These bits are used to set the minimum CS high time tSHSL between SPI burst transfer when accesses to flash. tSHSL is (SPI_MEM_CS_HOLD_DELAY\\[5:0\\] + 1) MSPI core clock cycles."]
    #[inline(always)]
    pub fn cs_hold_delay(&mut self) -> crate::FieldWriter<'_, CTRL2_SPEC, 6> {
        <crate::FieldWriter<'_, CTRL2_SPEC, 6>>::new(self, 25)
    }
    #[doc = "Bit 31 - The FSM will be reset."]
    #[inline(always)]
    pub fn sync_reset(&mut self) -> crate::BitWriter<'_, CTRL2_SPEC> {
        <crate::BitWriter<'_, CTRL2_SPEC>>::new(self, 31)
    }
}
#[doc = "`CTRL2` register"]
pub struct CTRL2_SPEC;
unsafe impl crate::RegisterSpec for CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x21;
}
