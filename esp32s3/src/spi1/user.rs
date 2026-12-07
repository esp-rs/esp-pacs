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
    #[doc = "Bit 9 - This bit, combined with SPI_MEM_CK_IDLE_EDGE bit, is used to change the clock mode 0~3 of SPI_CLK."]
    #[inline(always)]
    pub fn ck_out_edge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to enable 2-bm in DOUT phase in SPI1 write operation."]
    #[inline(always)]
    pub fn fwrite_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to enable 4-bm in DOUT phase in SPI1 write operation."]
    #[inline(always)]
    pub fn fwrite_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Set this bit to enable 2-bm in ADDR and DOUT phase in SPI1 write operation."]
    #[inline(always)]
    pub fn fwrite_dio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit to enable 4-bit-mode(4-bm) in ADDR and DOUT phase in SPI1 write operation."]
    #[inline(always)]
    pub fn fwrite_qio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 24 - DIN phase only access to high-part of the buffer SPI_MEM_W8_REG~SPI_MEM_W15_REG. 1: enable 0: disable."]
    #[inline(always)]
    pub fn usr_miso_highpart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - DOUT phase only access to high-part of the buffer SPI_MEM_W8_REG~SPI_MEM_W15_REG. 1: enable 0: disable."]
    #[inline(always)]
    pub fn usr_mosi_highpart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - SPI_CLK is disabled(No clock edges) in DUMMY phase when the bit is enable."]
    #[inline(always)]
    pub fn usr_dummy_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Set this bit to enable the DOUT phase of an write-data operation."]
    #[inline(always)]
    pub fn usr_mosi(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Set this bit to enable enable the DIN phase of a read-data operation."]
    #[inline(always)]
    pub fn usr_miso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set this bit to enable enable the DUMMY phase of an operation."]
    #[inline(always)]
    pub fn usr_dummy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set this bit to enable enable the ADDR phase of an operation."]
    #[inline(always)]
    pub fn usr_addr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set this bit to enable enable the CMD phase of an operation."]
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
    #[doc = "Bit 9 - This bit, combined with SPI_MEM_CK_IDLE_EDGE bit, is used to change the clock mode 0~3 of SPI_CLK."]
    #[inline(always)]
    pub fn ck_out_edge(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 12 - Set this bit to enable 2-bm in DOUT phase in SPI1 write operation."]
    #[inline(always)]
    pub fn fwrite_dual(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to enable 4-bm in DOUT phase in SPI1 write operation."]
    #[inline(always)]
    pub fn fwrite_quad(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Set this bit to enable 2-bm in ADDR and DOUT phase in SPI1 write operation."]
    #[inline(always)]
    pub fn fwrite_dio(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set this bit to enable 4-bit-mode(4-bm) in ADDR and DOUT phase in SPI1 write operation."]
    #[inline(always)]
    pub fn fwrite_qio(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 24 - DIN phase only access to high-part of the buffer SPI_MEM_W8_REG~SPI_MEM_W15_REG. 1: enable 0: disable."]
    #[inline(always)]
    pub fn usr_miso_highpart(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - DOUT phase only access to high-part of the buffer SPI_MEM_W8_REG~SPI_MEM_W15_REG. 1: enable 0: disable."]
    #[inline(always)]
    pub fn usr_mosi_highpart(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - SPI_CLK is disabled(No clock edges) in DUMMY phase when the bit is enable."]
    #[inline(always)]
    pub fn usr_dummy_idle(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Set this bit to enable the DOUT phase of an write-data operation."]
    #[inline(always)]
    pub fn usr_mosi(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Set this bit to enable enable the DIN phase of a read-data operation."]
    #[inline(always)]
    pub fn usr_miso(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set this bit to enable enable the DUMMY phase of an operation."]
    #[inline(always)]
    pub fn usr_dummy(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to enable enable the ADDR phase of an operation."]
    #[inline(always)]
    pub fn usr_addr(&mut self) -> crate::BitWriter<'_, USER_SPEC> {
        <crate::BitWriter<'_, USER_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit to enable enable the CMD phase of an operation."]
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
    const RESET_VALUE: u32 = 0x8000_0000;
}
