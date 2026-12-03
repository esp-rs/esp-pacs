#[doc = "Register `PMS_ATTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PMS_ATTR` writer"]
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
    #[doc = "Configures the execution authority of REE_MODE (0-2) in region (0-2)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `R0_PMS_X` field.</div>"]
    #[inline(always)]
    pub fn r_pms_x(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n * 4)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures the execution authority of REE_MODE (0-2) in region (0-2)."]
    #[inline(always)]
    pub fn r_pms_x_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 4, 1, 3)
    }
    #[doc = "Configures the write authority of REE_MODE (0-2) in region (0-2)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `R0_PMS_W` field.</div>"]
    #[inline(always)]
    pub fn r_pms_w(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n * 4 + 1)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures the write authority of REE_MODE (0-2) in region (0-2)."]
    #[inline(always)]
    pub fn r_pms_w_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 1, 4, 1, 3)
    }
    #[doc = "Configures the read authority of REE_MODE (0-2) in region (0-2)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `R0_PMS_R` field.</div>"]
    #[inline(always)]
    pub fn r_pms_r(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n * 4 + 2)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures the read authority of REE_MODE (0-2) in region (0-2)."]
    #[inline(always)]
    pub fn r_pms_r_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 2, 4, 1, 3)
    }
    #[doc = "Bit 11 - Set 1 to lock region0 configuration"]
    #[inline(always)]
    pub fn lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Configures the execution authority of REE_MODE (0-2) in region (0-2)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `R0_PMS_X` field.</div>"]
    #[inline(always)]
    pub fn r_pms_x(&mut self, n: u8) -> crate::BitWriter<'_, PMS_ATTR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, PMS_ATTR_SPEC>>::new(self, n * 4)
    }
    #[doc = "Configures the write authority of REE_MODE (0-2) in region (0-2)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `R0_PMS_W` field.</div>"]
    #[inline(always)]
    pub fn r_pms_w(&mut self, n: u8) -> crate::BitWriter<'_, PMS_ATTR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, PMS_ATTR_SPEC>>::new(self, n * 4 + 1)
    }
    #[doc = "Configures the read authority of REE_MODE (0-2) in region (0-2)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `R0_PMS_R` field.</div>"]
    #[inline(always)]
    pub fn r_pms_r(&mut self, n: u8) -> crate::BitWriter<'_, PMS_ATTR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, PMS_ATTR_SPEC>>::new(self, n * 4 + 2)
    }
    #[doc = "Bit 11 - Set 1 to lock region0 configuration"]
    #[inline(always)]
    pub fn lock(&mut self) -> crate::BitWriter<'_, PMS_ATTR_SPEC> {
        <crate::BitWriter<'_, PMS_ATTR_SPEC>>::new(self, 11)
    }
}
#[doc = "`PMS_ATTR` register"]
pub struct PMS_ATTR_SPEC;
unsafe impl crate::RegisterSpec for PMS_ATTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
