#[doc = "Register `CACHE_FCTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_FCTRL` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable Cache's access and SPI0's transfer."]
    #[inline(always)]
    pub fn cache_req_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to enable SPI0 read flash with 32 bits address. The value of SPI_MEM_USR_ADDR_BITLEN should be 31."]
    #[inline(always)]
    pub fn cache_usr_cmd_4byte(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - 1: The command value of SPI0 reads flash is SPI_MEM_USR_COMMAND_VALUE. 0: Hardware read command value, controlled by SPI_MEM_FREAD_QIO, SPI_MEM_FREAD_DIO, SPI_MEM_FREAD_QUAD, SPI_MEM_FREAD_DUAL and SPI_MEM_FASTRD_MODE bits."]
    #[inline(always)]
    pub fn cache_flash_usr_cmd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - When SPI0 accesses to flash, set this bit to enable 2-bm in DIN phase."]
    #[inline(always)]
    pub fn fdin_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - When SPI0 accesses to flash, set this bit to enable 2-bm in DOUT phase."]
    #[inline(always)]
    pub fn fdout_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - When SPI0 accesses to flash, set this bit to enable 2-bm in ADDR phase."]
    #[inline(always)]
    pub fn faddr_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - When SPI0 accesses to flash, set this bit to enable 4-bm in DIN phase."]
    #[inline(always)]
    pub fn fdin_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - When SPI0 accesses to flash, set this bit to enable 4-bm in DOUT phase."]
    #[inline(always)]
    pub fn fdout_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - When SPI0 accesses to flash, set this bit to enable 4-bm in ADDR phase."]
    #[inline(always)]
    pub fn faddr_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to enable Cache's access and SPI0's transfer."]
    #[inline(always)]
    pub fn cache_req_en(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to enable SPI0 read flash with 32 bits address. The value of SPI_MEM_USR_ADDR_BITLEN should be 31."]
    #[inline(always)]
    pub fn cache_usr_cmd_4byte(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1: The command value of SPI0 reads flash is SPI_MEM_USR_COMMAND_VALUE. 0: Hardware read command value, controlled by SPI_MEM_FREAD_QIO, SPI_MEM_FREAD_DIO, SPI_MEM_FREAD_QUAD, SPI_MEM_FREAD_DUAL and SPI_MEM_FASTRD_MODE bits."]
    #[inline(always)]
    pub fn cache_flash_usr_cmd(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - When SPI0 accesses to flash, set this bit to enable 2-bm in DIN phase."]
    #[inline(always)]
    pub fn fdin_dual(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - When SPI0 accesses to flash, set this bit to enable 2-bm in DOUT phase."]
    #[inline(always)]
    pub fn fdout_dual(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - When SPI0 accesses to flash, set this bit to enable 2-bm in ADDR phase."]
    #[inline(always)]
    pub fn faddr_dual(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - When SPI0 accesses to flash, set this bit to enable 4-bm in DIN phase."]
    #[inline(always)]
    pub fn fdin_quad(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - When SPI0 accesses to flash, set this bit to enable 4-bm in DOUT phase."]
    #[inline(always)]
    pub fn fdout_quad(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - When SPI0 accesses to flash, set this bit to enable 4-bm in ADDR phase."]
    #[inline(always)]
    pub fn faddr_quad(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 8)
    }
}
#[doc = "`CACHE_FCTRL` register"]
pub struct CACHE_FCTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_FCTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
