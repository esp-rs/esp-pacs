#[doc = "Register `SMEM_DOUT_HEX_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SMEM_DOUT_HEX_MODE` writer"]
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
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DOUT8_MODE` field.</div>"]
    #[inline(always)]
    pub fn dout_mode(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn dout_mode_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn douts_hex_mode(&self) -> crate::BitReader {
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
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DOUT8_MODE` field.</div>"]
    #[inline(always)]
    pub fn dout_mode(&mut self, n: u8) -> crate::BitWriter<'_, SMEM_DOUT_HEX_MODE_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, SMEM_DOUT_HEX_MODE_SPEC>>::new(self, n)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn douts_hex_mode(&mut self) -> crate::BitWriter<'_, SMEM_DOUT_HEX_MODE_SPEC> {
        <crate::BitWriter<'_, SMEM_DOUT_HEX_MODE_SPEC>>::new(self, 8)
    }
}
#[doc = "`SMEM_DOUT_HEX_MODE` register"]
pub struct SMEM_DOUT_HEX_MODE_SPEC;
unsafe impl crate::RegisterSpec for SMEM_DOUT_HEX_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
