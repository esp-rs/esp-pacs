#[doc = "Register `BLE_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - software sleep request config for ble"]
    #[inline(always)]
    pub fn ble_sw_sleep_req(&mut self) -> crate::BitWriter<'_, BLE_CTRL_SPEC> {
        <crate::BitWriter<'_, BLE_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - software wakeup request config for ble"]
    #[inline(always)]
    pub fn ble_sw_wakeup_req(&mut self) -> crate::BitWriter<'_, BLE_CTRL_SPEC> {
        <crate::BitWriter<'_, BLE_CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`BLE_CTRL` register"]
pub struct BLE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for BLE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
