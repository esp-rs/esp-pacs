#[doc = "Register `ECC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ECC_CTRL` writer"]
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
    #[doc = "Bits 5:10"]
    #[inline(always)]
    pub fn ecc_err_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x3f) as u8)
    }
    #[doc = "Bits 11:16"]
    #[inline(always)]
    pub fn fmem_ecc_err_int_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x3f) as u8)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn fmem_ecc_err_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn fmem_page_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn fmem_ecc_addr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn usr_ecc_addr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn ecc_continue_record_err_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:31"]
    #[inline(always)]
    pub fn ecc_err_bits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 5:10"]
    #[inline(always)]
    pub fn ecc_err_cnt(&mut self) -> crate::FieldWriter<'_, ECC_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, ECC_CTRL_SPEC, 6>>::new(self, 5)
    }
    #[doc = "Bits 11:16"]
    #[inline(always)]
    pub fn fmem_ecc_err_int_num(&mut self) -> crate::FieldWriter<'_, ECC_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, ECC_CTRL_SPEC, 6>>::new(self, 11)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn fmem_ecc_err_int_en(&mut self) -> crate::BitWriter<'_, ECC_CTRL_SPEC> {
        <crate::BitWriter<'_, ECC_CTRL_SPEC>>::new(self, 17)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn fmem_page_size(&mut self) -> crate::FieldWriter<'_, ECC_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ECC_CTRL_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn fmem_ecc_addr_en(&mut self) -> crate::BitWriter<'_, ECC_CTRL_SPEC> {
        <crate::BitWriter<'_, ECC_CTRL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn usr_ecc_addr_en(&mut self) -> crate::BitWriter<'_, ECC_CTRL_SPEC> {
        <crate::BitWriter<'_, ECC_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn ecc_continue_record_err_en(&mut self) -> crate::BitWriter<'_, ECC_CTRL_SPEC> {
        <crate::BitWriter<'_, ECC_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:31"]
    #[inline(always)]
    pub fn ecc_err_bits(&mut self) -> crate::FieldWriter<'_, ECC_CTRL_SPEC, 7> {
        <crate::FieldWriter<'_, ECC_CTRL_SPEC, 7>>::new(self, 25)
    }
}
#[doc = "`ECC_CTRL` register"]
pub struct ECC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for ECC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100_5000;
}
