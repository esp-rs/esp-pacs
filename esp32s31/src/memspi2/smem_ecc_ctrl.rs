#[doc = "Register `SMEM_ECC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SMEM_ECC_CTRL` writer"]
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
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn ecc_err_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn page_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn ecc_addr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn ecc_err_int_en(&mut self) -> crate::BitWriter<'_, SMEM_ECC_CTRL_SPEC> {
        <crate::BitWriter<'_, SMEM_ECC_CTRL_SPEC>>::new(self, 17)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn page_size(&mut self) -> crate::FieldWriter<'_, SMEM_ECC_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, SMEM_ECC_CTRL_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn ecc_addr_en(&mut self) -> crate::BitWriter<'_, SMEM_ECC_CTRL_SPEC> {
        <crate::BitWriter<'_, SMEM_ECC_CTRL_SPEC>>::new(self, 20)
    }
}
#[doc = "`SMEM_ECC_CTRL` register"]
pub struct SMEM_ECC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SMEM_ECC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0008_0000;
}
