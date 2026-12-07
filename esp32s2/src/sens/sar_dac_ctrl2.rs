#[doc = "Register `SAR_DAC_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_DAC_CTRL2` writer"]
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
    #[doc = "DC offset for DAC(1-2) CW generator."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_DC1` field.</div>"]
    #[inline(always)]
    pub fn dac_dc(&self, n: u8) -> crate::FieldReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader>::new(((self.bits >> (n * 8)) & 0xff) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "DC offset for DAC(1-2) CW generator."]
    #[inline(always)]
    pub fn dac_dc_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader> {
        crate::FieldArrayIter::new(self.bits, 0, 8, 0xff, 2)
    }
    #[doc = "DAC(1-2) scaling. 00: no scale. 01: scale to 1/2. 10: scale to 1/4. 11: scale to 1/8."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_SCALE1` field.</div>"]
    #[inline(always)]
    pub fn dac_scale(&self, n: u8) -> crate::FieldReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader>::new(((self.bits >> (n * 2 + 16)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "DAC(1-2) scaling. 00: no scale. 01: scale to 1/2. 10: scale to 1/4. 11: scale to 1/8."]
    #[inline(always)]
    pub fn dac_scale_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader> {
        crate::FieldArrayIter::new(self.bits, 16, 2, 3, 2)
    }
    #[doc = "Invert DAC(1-2). 00: do not invert any bits. 01: invert all bits. 10: invert MSB. 11: invert all bits except MSB."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_INV1` field.</div>"]
    #[inline(always)]
    pub fn dac_inv(&self, n: u8) -> crate::FieldReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader>::new(((self.bits >> (n * 2 + 20)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Invert DAC(1-2). 00: do not invert any bits. 01: invert all bits. 10: invert MSB. 11: invert all bits except MSB."]
    #[inline(always)]
    pub fn dac_inv_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader> {
        crate::FieldArrayIter::new(self.bits, 20, 2, 3, 2)
    }
    #[doc = "1: to select CW generator as source to PDAC(1-2)_DAC\\[7:0\\] 0: to select register reg_pdac(1-2)_dac\\[7:0\\] as source to PDAC(1-2)_DAC\\[7:0\\]"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_CW_EN1` field.</div>"]
    #[inline(always)]
    pub fn dac_cw_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 24)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "1: to select CW generator as source to PDAC(1-2)_DAC\\[7:0\\] 0: to select register reg_pdac(1-2)_dac\\[7:0\\] as source to PDAC(1-2)_DAC\\[7:0\\]"]
    #[inline(always)]
    pub fn dac_cw_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 24, 1, 1, 2)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "DC offset for DAC(1-2) CW generator."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_DC1` field.</div>"]
    #[inline(always)]
    pub fn dac_dc(&mut self, n: u8) -> crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 8> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 8>>::new(self, n * 8)
    }
    #[doc = "DAC(1-2) scaling. 00: no scale. 01: scale to 1/2. 10: scale to 1/4. 11: scale to 1/8."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_SCALE1` field.</div>"]
    #[inline(always)]
    pub fn dac_scale(&mut self, n: u8) -> crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 2> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 2>>::new(self, n * 2 + 16)
    }
    #[doc = "Invert DAC(1-2). 00: do not invert any bits. 01: invert all bits. 10: invert MSB. 11: invert all bits except MSB."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_INV1` field.</div>"]
    #[inline(always)]
    pub fn dac_inv(&mut self, n: u8) -> crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 2> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, SAR_DAC_CTRL2_SPEC, 2>>::new(self, n * 2 + 20)
    }
    #[doc = "1: to select CW generator as source to PDAC(1-2)_DAC\\[7:0\\] 0: to select register reg_pdac(1-2)_dac\\[7:0\\] as source to PDAC(1-2)_DAC\\[7:0\\]"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DAC_CW_EN1` field.</div>"]
    #[inline(always)]
    pub fn dac_cw_en(&mut self, n: u8) -> crate::BitWriter<'_, SAR_DAC_CTRL2_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter<'_, SAR_DAC_CTRL2_SPEC>>::new(self, n + 24)
    }
}
#[doc = "`SAR_DAC_CTRL2` register"]
pub struct SAR_DAC_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for SAR_DAC_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0300_0000;
}
