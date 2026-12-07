#[doc = "Register `DPC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPC_CTRL` writer"]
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
    #[doc = "Bit 0 - this bit configures the check mode enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dpc_check_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this bit configures the sta dpc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn sta_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - this bit configures the dyn dpc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dyn_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - this bit configures input image type select when in check mode, 0: white img, 1: black img"]
    #[inline(always)]
    pub fn dpc_black_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - this bit configures dyn dpc method select. 0: simple method, 1: hard method"]
    #[inline(always)]
    pub fn dpc_method_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - this bit configures output pixel data when in check mode or not. 0: no data output, 1: data output"]
    #[inline(always)]
    pub fn dpc_check_od_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures the check mode enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dpc_check_en(&mut self) -> crate::BitWriter<'_, DPC_CTRL_SPEC> {
        <crate::BitWriter<'_, DPC_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this bit configures the sta dpc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn sta_en(&mut self) -> crate::BitWriter<'_, DPC_CTRL_SPEC> {
        <crate::BitWriter<'_, DPC_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - this bit configures the dyn dpc enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dyn_en(&mut self) -> crate::BitWriter<'_, DPC_CTRL_SPEC> {
        <crate::BitWriter<'_, DPC_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - this bit configures input image type select when in check mode, 0: white img, 1: black img"]
    #[inline(always)]
    pub fn dpc_black_en(&mut self) -> crate::BitWriter<'_, DPC_CTRL_SPEC> {
        <crate::BitWriter<'_, DPC_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - this bit configures dyn dpc method select. 0: simple method, 1: hard method"]
    #[inline(always)]
    pub fn dpc_method_sel(&mut self) -> crate::BitWriter<'_, DPC_CTRL_SPEC> {
        <crate::BitWriter<'_, DPC_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - this bit configures output pixel data when in check mode or not. 0: no data output, 1: data output"]
    #[inline(always)]
    pub fn dpc_check_od_en(&mut self) -> crate::BitWriter<'_, DPC_CTRL_SPEC> {
        <crate::BitWriter<'_, DPC_CTRL_SPEC>>::new(self, 5)
    }
}
#[doc = "`DPC_CTRL` register"]
pub struct DPC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DPC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
