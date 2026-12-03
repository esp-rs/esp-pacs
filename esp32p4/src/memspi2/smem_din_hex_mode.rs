#[doc = "Register `SMEM_DIN_HEX_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SMEM_DIN_HEX_MODE` writer"]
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
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DIN8_MODE` field.</div>"]
    #[inline(always)]
    pub fn din_mode(&self, n: u8) -> crate::FieldReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldReader>::new(((self.bits >> (n * 3)) & 7) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn din_mode_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader> {
        crate::FieldArrayIter::new(self.bits, 0, 3, 7, 8)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn dins_hex_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 7) as u8)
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
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DIN8_MODE` field.</div>"]
    #[inline(always)]
    pub fn din_mode(&mut self, n: u8) -> crate::FieldWriter<'_, SMEM_DIN_HEX_MODE_SPEC, 3> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldWriter<'_, SMEM_DIN_HEX_MODE_SPEC, 3>>::new(self, n * 3)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn dins_hex_mode(&mut self) -> crate::FieldWriter<'_, SMEM_DIN_HEX_MODE_SPEC, 3> {
        <crate::FieldWriter<'_, SMEM_DIN_HEX_MODE_SPEC, 3>>::new(self, 24)
    }
}
#[doc = "`SMEM_DIN_HEX_MODE` register"]
pub struct SMEM_DIN_HEX_MODE_SPEC;
unsafe impl crate::RegisterSpec for SMEM_DIN_HEX_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
