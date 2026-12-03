#[doc = "Register `OUT_DSCR_PORT_BLK_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_DSCR_PORT_BLK_CH%s` writer"]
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
    #[doc = "Bits 0:13 - Set the vertical height of tx block size in dscr port mode"]
    #[inline(always)]
    pub fn out_dscr_port_blk_h_ch(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 14:27 - Set the horizontal width of tx block size in dscr port mode"]
    #[inline(always)]
    pub fn out_dscr_port_blk_v_ch(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - Set the vertical height of tx block size in dscr port mode"]
    #[inline(always)]
    pub fn out_dscr_port_blk_h_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, OUT_DSCR_PORT_BLK_CH_SPEC, 14, u16> {
        <crate::FieldWriter<'_, OUT_DSCR_PORT_BLK_CH_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bits 14:27 - Set the horizontal width of tx block size in dscr port mode"]
    #[inline(always)]
    pub fn out_dscr_port_blk_v_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, OUT_DSCR_PORT_BLK_CH_SPEC, 14, u16> {
        <crate::FieldWriter<'_, OUT_DSCR_PORT_BLK_CH_SPEC, 14, u16>>::new(self, 14)
    }
}
#[doc = "`OUT_DSCR_PORT_BLK_CH%s` register"]
pub struct OUT_DSCR_PORT_BLK_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_DSCR_PORT_BLK_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0004_8012;
}
