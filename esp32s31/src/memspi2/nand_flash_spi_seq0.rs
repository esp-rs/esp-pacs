#[doc = "Register `NAND_FLASH_SPI_SEQ0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn seq_tail_flg(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sr_chk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:5"]
    #[inline(always)]
    pub fn din_index(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x0f) as u8)
    }
    #[doc = "Bits 6:9"]
    #[inline(always)]
    pub fn addr_index(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x0f) as u8)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn req_or_cfg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:14"]
    #[inline(always)]
    pub fn cmd_index(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x0f) as u8)
    }
}
#[doc = "`NAND_FLASH_SPI_SEQ0` register"]
pub struct NAND_FLASH_SPI_SEQ0_SPEC;
unsafe impl crate::RegisterSpec for NAND_FLASH_SPI_SEQ0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
