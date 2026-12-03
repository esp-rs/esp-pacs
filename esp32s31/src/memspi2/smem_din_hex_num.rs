#[doc = "Register `SMEM_DIN_HEX_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SMEM_DIN_HEX_NUM` writer"]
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
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DIN8_NUM` field.</div>"]
    #[inline(always)]
    pub fn din_num(&self, n: u8) -> crate::FieldReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldReader>::new(((self.bits >> (n * 2)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn din_num_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader> {
        crate::FieldArrayIter::new(self.bits, 0, 2, 3, 8)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn dins_hex_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DIN8_NUM` field.</div>"]
    #[inline(always)]
    pub fn din_num(&mut self, n: u8) -> crate::FieldWriter<'_, SMEM_DIN_HEX_NUM_SPEC, 2> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldWriter<'_, SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, n * 2)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn dins_hex_num(&mut self) -> crate::FieldWriter<'_, SMEM_DIN_HEX_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, SMEM_DIN_HEX_NUM_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`SMEM_DIN_HEX_NUM` register"]
pub struct SMEM_DIN_HEX_NUM_SPEC;
unsafe impl crate::RegisterSpec for SMEM_DIN_HEX_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
