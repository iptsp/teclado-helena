//Teclado Helena is a keyboard designed to better the experience mainly of users with cerebral palsy.
//        Copyright (C) 2024-2026  Instituto de Pesquisas Tecnológicas
// This file is part of Teclado Helena.
//
//     Teclado Helena is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
//     Teclado Helena is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
//     You should have received a copy of the GNU General Public License
// along with Teclado Helena. If not, see <https://www.gnu.org/licenses/>6.

import './styles/style.css';

const currentUrl = new URL(window.location.href);
const currentHost = currentUrl.hostname;

const endpoint = `http://${currentHost}:8080/api/v1`;
const websocketEndpoint = `ws://${currentHost}:8080/websocket`;

let hasPointerEvents = (('PointerEvent' in window) || (window.navigator && 'msPointerEnabled' in window.navigator));
let isTouch = (('ontouchstart' in window) || (navigator.MaxTouchPoints > 0) || (navigator.msMaxTouchPoints > 0));

let pointerDownEvent = hasPointerEvents ? 'pointerdown' : isTouch ? 'touchstart' : 'mousedown';
let pointerUpEvent = hasPointerEvents ? 'pointerup' : isTouch ? 'touchend' : 'mouseup';
let pointerCancelEvent = hasPointerEvents ? 'pointercancel' : 'touchcancel';
let pointerMoveEvent = hasPointerEvents ? 'pointermove' : isTouch ? 'touchmove' : 'mousemove';

let isMouseEnabled = false;

const audioCtx = new (window.AudioContext || window.webkitAudioContext)();
let audioBuffer = null;

const timeLimitLongPress = 500;

const scrollSensitivity = 4;

let wordBuffer = '';
let diacriticBuffer = '';
let wordsList = [];

const fetchWordsList = async () => {
    try {
        const response = await fetch('dataset/wordsList');

        if (!response.ok) {
            throw new Error(`HTTP error! status: ${response.status}`);
        }

        const text = await response.text();
  
        const words = text.split('\n').filter(Boolean);
  
        return words;
    } catch (error) {
        console.error("There was a problem fetching the words list: ", error);
    }
}

fetchWordsList().then(words => {
    wordsList = words;
});

const findAllWordsStartingWith = (searchString) => {
    const matchingWords = [];
    
    for (const word of wordsList) {
        if (word.startsWith(searchString)) {
            matchingWords.push(word);
        }
    }

    return matchingWords;
}

const clearWordBuffer = () => {
    wordBuffer = '';
}

const appendToWordBuffer = (text) => {
    wordBuffer += text;
}

const clearDiacriticsBuffer = () => {
    diacriticBuffer = '';
}

const processKeyWordBuffer = (text) => {
    const diacritics = ["tilde", "circumflex", "acute", "crasis"];
    const charRegex = /^[a-z]$/i;

    if (diacriticBuffer === "") {
        if (charRegex.test(text)) {
            appendToWordBuffer(text);
        } else if (text === "cedilla") {
            appendToWordBuffer("ç");
        } else if (diacritics.includes(text)) {
            var shiftActive = document.querySelector('[data-key=shift]').classList.contains("activated");
            if (shiftActive && text === "tilde") {
                diacriticBuffer = "circumflex";
            } else if (shiftActive && text === "acute") {
                diacriticBuffer = "crasis";
            } else {
                diacriticBuffer = text;
            }
        } else {
            clearWordBuffer();
        }
    } else {
        if (diacriticBuffer === "tilde") {
            if (text === "a") {
                appendToWordBuffer("ã");
                clearDiacriticsBuffer()
            } else if (text === "o") {
                appendToWordBuffer("õ");
                clearDiacriticsBuffer()
            } else {
                clearWordBuffer();
                clearDiacriticsBuffer()

            }
        } else if (diacriticBuffer === "circumflex") {
            if (text === "a") {
                appendToWordBuffer("â");
                clearDiacriticsBuffer()
            } else if (text === "e") {
                appendToWordBuffer("ê");
                clearDiacriticsBuffer()
            } else if (text === "o") {
                appendToWordBuffer("ô");
                clearDiacriticsBuffer()
            } else {
                clearWordBuffer();
                clearDiacriticsBuffer()

            }
        } else if (diacriticBuffer === "acute") {
            if (text === "a") {
                appendToWordBuffer("á");
                clearDiacriticsBuffer()
            } else if (text === "e") {
                appendToWordBuffer("é");
                clearDiacriticsBuffer()
            } else if (text === "i") {
                appendToWordBuffer("í");
                clearDiacriticsBuffer()
            } else if (text === "o") {
                appendToWordBuffer("ó");
                clearDiacriticsBuffer()
            } else if (text === "u") {
                appendToWordBuffer("ú");
                clearDiacriticsBuffer()
            } else {
                clearWordBuffer();
                clearDiacriticsBuffer()

            }
        } else if (diacriticBuffer === "crasis") {
            if (text === "a") {
                appendToWordBuffer("à");
                clearDiacriticsBuffer()
            } else if (text === "e") {
                appendToWordBuffer("è");
                clearDiacriticsBuffer()
            } else if (text === "i") {
                appendToWordBuffer("ì");
                clearDiacriticsBuffer()
            } else if (text === "o") {
                appendToWordBuffer("ò");
                clearDiacriticsBuffer()
            } else if (text === "u") {
                appendToWordBuffer("ù");
                clearDiacriticsBuffer()
            } else {
                clearWordBuffer();
                clearDiacriticsBuffer()
            }
        }
    }

    updateWordSuggestions();
}

const updateWordSuggestions = () => {
    const matchingWords = findAllWordsStartingWith(wordBuffer);
    let suggestionAButton = document.getElementById('word-suggestion-a');
    let suggestionBButton = document.getElementById('word-suggestion-b');
    let suggestionCButton = document.getElementById('word-suggestion-c');

    suggestionAButton.textContent = "";
    suggestionBButton.textContent = "";
    suggestionCButton.textContent = "";
    suggestionAButton.disabled = true;
    suggestionBButton.disabled = true;
    suggestionCButton.disabled = true;

    if (wordBuffer.length > 0) {
        const words = findAllWordsStartingWith(wordBuffer);
        suggestionAButton.textContent = `"${wordBuffer}"`;
        suggestionAButton.disabled = false;

        if (words.length > 0) {
            suggestionBButton.textContent = words[0];
            suggestionBButton.disabled = false;
        }

        if (words.length > 1) {
            suggestionCButton.textContent = words[1];
            suggestionCButton.disabled = false;
        }
    }
}

const bindSuggestions = () => {
    let suggestionAButton = document.getElementById('word-suggestion-a');
    let suggestionBButton = document.getElementById('word-suggestion-b');
    let suggestionCButton = document.getElementById('word-suggestion-c');

    suggestionAButton.addEventListener(pointerUpEvent, async (event) => {
        await stringInput(" ");
        clearWordBuffer();
        clearDiacriticsBuffer();
        updateWordSuggestions();
        playKeyPressAudio();
    });

    suggestionBButton.addEventListener(pointerUpEvent, async (event) => {
        await stringInput(suggestionBButton.textContent.slice(wordBuffer.length) + " ");
        clearWordBuffer();
        clearDiacriticsBuffer();
        updateWordSuggestions();
        playKeyPressAudio();
    });

    suggestionCButton.addEventListener(pointerUpEvent, async (event) => {
        await stringInput(suggestionCButton.textContent.slice(wordBuffer.length) + " ");
        clearWordBuffer();
        clearDiacriticsBuffer();
        updateWordSuggestions();
        playKeyPressAudio();
    });
}
bindSuggestions();

let socket;
const connect = () => {
    if (socket && socket.readyState === WebSocket.OPEN) {
        socket.close();
    }

    socket = new WebSocket(websocketEndpoint);

    socket.addEventListener("open", (event) => {
        console.log("Connected to the WebSocket server");
    });

    socket.addEventListener("close", (event) => {
        console.log("WebSocket connection closed by the server, reconnecting...");
        handleReconnect();
    });
    
    socket.addEventListener("error", (event) => {
        console.error("WebSocket error observed:", event);
        handleReconnect();
    });
}

const handleReconnect = () => {
    setTimeout(connect, 5000);
}

connect();
  
// Listen for messages
socket.addEventListener("message", (event) => {
    console.log("Message from server ", event.data);
});

const loadKeyPressAudio = async () => {
    try {
        const response = await fetch("./audio/key-press.mp3");
        const buffer = await response.arrayBuffer();
        audioBuffer = await audioCtx.decodeAudioData(buffer);
    } catch (error) {
        console.error(error);
    }
}

const MutedKeys = {
    DELETE: 'DELETE',
    BACKSPACE: 'BACKSPACE',
    MOUSE: 'MOUSE'
};

const Event = {
    PRESSED: "press",
    RELEASED: "release"
}

const inputText = async (text, event) => {
    socket.send(JSON.stringify({"action": "KeyPress", "data": {"key": text, "state": event}}));
}

const leftPress = async () => {
    socket.send(JSON.stringify({"action": "MouseClick", "data": {"button": "left", "state": "press"}}));
}

const leftRelease = async () => {
    socket.send(JSON.stringify({"action": "MouseClick", "data": {"button": "left", "state": "release"}}));
}

const rightClick = async () => {
    socket.send(JSON.stringify({"action": "MouseClick", "data": {"button": "right", "state": "press"}}));
    const request = {
        method: 'POST',
        body: {},
        headers: {
            'Content-Type': 'application/json'
        }
    }
    const response = await fetch(`${endpoint}/systems/mouses/buttons/right/events/click`, request);
    return await response.json();
}

const scrollUp = async (units) => {
    socket.send(JSON.stringify({"action": "MouseScroll", "data": {"direction": "up", "amount": units}}));
}

const scrollDown = async (units) => {
    socket.send(JSON.stringify({"action": "MouseScroll", "data": {"direction": "down", "amount": units}}));
}

const move = async (x, y) => {
    socket.send(JSON.stringify({"action": "MouseMove", "data": {"dx": x, "dy": y}}));
}

const stringInput = async (text) => {
    socket.send(JSON.stringify({"action": "StringInput", "data": {"text": text}}));
}

const api = {
    keyboard: {
        inputText
    },
    mouse: {
        leftPress,
        leftRelease,
        scrollUp,
        scrollDown,
        move
    }
}

const playLongPressAudio = async (element) => {
    try {
        var audioName = 'key-press';
        if (element != undefined && element.dataset != undefined && element.dataset['longPress'] != undefined) {
            var audioName = element.dataset['longPress'].toUpperCase();
        }
        playAudio(audioName);
    } catch (error) {
        console.error(error);
    }
}

const isMuted = (keyName) => {
     return Object.values(MutedKeys).indexOf(keyName) > -1;
}

const playKeyPressAudio = async (element) => {
    try {
        var audioName = 'key-press';
        if (element != undefined && element.dataset != undefined) {
            if (element.dataset['key'] != undefined) {
                var audioName = element.dataset['key'].toUpperCase();
            }
            if (element.dataset['shiftable'] != undefined
            && element.dataset['shiftable'] != "") {
                var shiftActive = document.querySelector('[data-key=shift]').classList.contains("activated");
                if (shiftActive) {
                    audioName = element.dataset['shiftable'].toUpperCase();
                }
            }
        }
        playAudio(audioName);
    } catch (error) {
        console.error(error);
    }
}

const playAudio = async (name) => {
    try {
        if (!name || isMuted(name)) name = 'key-press';
        const response =  await fetch(`./audio/${name}.mp3`);
        const buffer = await response.arrayBuffer();
        const audioBuffer = await audioCtx.decodeAudioData(buffer);

        const source = audioCtx.createBufferSource();
        source.buffer = audioBuffer;
        source.connect(audioCtx.destination);
        source.start();
    } catch (error) {
        console.error(error);
    }
}

const vibrateOnKeyPress = async () => {
    if (!navigator.vibrate) {
        return;
    }
    return navigator.vibrate(100);
}

const keyPressAllFeedback = async (element) => {
    await playKeyPressAudio(element);
    await vibrateOnKeyPress();
}

const setStylePressed = async (element, isPressed) => {
    if (element.classList.contains('activated')) return;
    if (isPressed) {
        element.classList.remove('active-fade');
        element.classList.add('active');
    } else {
        element.classList.remove('active');
        element.classList.add('active-fade');
    }
};

const setStyleShifted = async (element, isShifted) => {
    if (element.hasAttribute('data-shiftable')) {
        if (isShifted) {
            element.firstElementChild.classList.add('shifted');
        } else {
            element.firstElementChild.classList.remove('shifted');
        }
    }
};

const setStyleLongPressed = async (element, isLongPressed) => {
    if (element.hasAttribute('data-long-press')) {
        if (isLongPressed) {
            element.firstElementChild.classList.add('active');
        } else {
            element.firstElementChild.classList.remove('active');
        }
    }
};

const setFullScreen = async () => {
    if(document.fullscreenElement == null) {
        document.documentElement.requestFullscreen();
    }
};

const getKeyAndSendRequest = async (element, isLongPress, eventType) => {
    const text = element.dataset[isLongPress ? 'longPress' : 'key'];
    if(!text) return;
    if (eventType == Event.PRESSED) processKeyWordBuffer(text);
    try {
        await api.keyboard.inputText(text, eventType);
    } catch (error) {
        console.error(error);
    }
}

const deactivateStickyKeys = async (el) => {
    if (el.dataset['key'] != 'shift' &&
        el.dataset['key'] != 'ctrl' &&
        el.dataset['key'] != 'alt')
    document.querySelectorAll('[data-key=shift], [data-key=ctrl], [data-key=alt]')
        .forEach((element) => {
            if (el != element && element.classList.contains('activated')) {
                getKeyAndSendRequest(element, false, Event.RELEASED);
                element.classList.remove('activated');
            }
        });
    shiftingKeys(false);
}

const shiftingKeys = async (active) => {
    document.querySelectorAll('[data-shiftable]')
        .forEach((element) => {
            setStyleShifted(element, active);
        });
}

const bindKeys = () => {
    document.querySelectorAll('button.key')
        .forEach((element) => {
            let pressTimer;
            let isLongPressSent = false;

            const finishLongPress = () => {
                if (!element.hasAttribute('data-long-press')) return;
                clearTimeout(pressTimer);
                setStyleLongPressed(element, false);
                if (isLongPressSent) {
                    isLongPressSent = false;
                    getKeyAndSendRequest(element, true, Event.RELEASED);
                }
            };

            element.addEventListener(pointerDownEvent, async (event) => {
                element.setPointerCapture(event.pointerId);
                setStylePressed(element, true);
                if ((element.dataset['key'] != 'shift' &&
                    element.dataset['key'] != 'ctrl' &&
                    element.dataset['key'] != 'alt') ||
                    (element.dataset['key'] == 'shift' && !element.classList.contains('activated')) ||
                    (element.dataset['key'] == 'ctrl' && !element.classList.contains('activated')) ||
                    (element.dataset['key'] == 'alt' && !element.classList.contains('activated'))
                ) {
                    getKeyAndSendRequest(element, false, Event.PRESSED);
                }
                if (element.hasAttribute('data-long-press')) {
                    pressTimer = setTimeout(async () => {
                        isLongPressSent = true;
                        setStyleLongPressed(element, true);
                        getKeyAndSendRequest(element, true, Event.PRESSED);
                        playLongPressAudio(element);
                    }, timeLimitLongPress);
                }

                if (element.hasAttribute('data-feedback')) {
                    keyPressAllFeedback(element);
                }
            });

            element.addEventListener(pointerUpEvent, async (event) => {
                setFullScreen();
                setStylePressed(element, false);
                finishLongPress();
                if ((element.dataset['key'] != 'shift' &&
                    element.dataset['key'] != 'ctrl' &&
                    element.dataset['key'] != 'alt') ||
                    (element.dataset['key'] == 'shift' && element.classList.contains('activated')) ||
                    (element.dataset['key'] == 'ctrl' && element.classList.contains('activated')) ||
                    (element.dataset['key'] == 'alt' && element.classList.contains('activated'))
                    ) {
                    getKeyAndSendRequest(element, false, Event.RELEASED);
                    deactivateStickyKeys(element);
                }
            });

            element.addEventListener(pointerCancelEvent, async (event) => {
                setStylePressed(element, false);
                finishLongPress();
                // An activated sticky key stays held until the next tap
                if (!element.classList.contains('activated')) {
                    getKeyAndSendRequest(element, false, Event.RELEASED);
                    deactivateStickyKeys(element);
                }
            });
        });

    const shiftingKey = async () => {
        document.querySelectorAll('[data-key="shift"]')
            .forEach((element) => {
                element.addEventListener(pointerUpEvent, async (event) => {
                    if (element.classList.contains('activated')) {
                        element.classList.remove('activated');
                        shiftingKeys(false);
                    } else {
                        element.classList.add('activated');
                        element.classList.remove('active-fade');
                        shiftingKeys(true);
                    }
                });
            });
        }

        shiftingKey();

        document.querySelectorAll('[data-key="ctrl"], [data-key="alt"]')
                .forEach((element) => {
                    element.addEventListener(pointerUpEvent, async (event) => {
                        if (element.classList.contains('activated')) {
                            element.classList.remove('activated');
                        } else {
                            element.classList.add('activated');
                            element.classList.remove('active-fade');
                        }
                    });
                });

    // Suppress double-tap magnifying glass on Safari
    document.querySelector('#root').addEventListener('touchend', (event) => {
        event.preventDefault();
    });
}

const mouseLeftClick = async () => {
    try {
        await api.mouse.leftClick();
    } catch (error) {
        console.error(error);
    }
}

const mouseLeftPress = async () => {
    try {
        await api.mouse.leftPress();
    } catch (error) {
        console.error(error);
    }
}

const mouseLeftRelease = async () => {
    try {
        await api.mouse.leftRelease();
    } catch (error) {
        console.error(error);
    }
}

const mouseRightClick = async () => {
    try {
        await api.mouse.rightClick();
    } catch (error) {
        console.error(error);
    }
}

const mouseScrollUp = async (units) => {
    try {
        await api.mouse.scrollUp(units);
    } catch (error) {
        console.error(error);
    }
}

const mouseScrollDown = async (units) => {
    try {
        await api.mouse.scrollDown(units);
    } catch (error) {
        console.error(error);
    }
}

const mouseMove = async (x, y) => {
    try {
        await api.mouse.move(x, y);
    } catch (error) {
        console.error(error);
    }
}

const toggleMouse = () => {

    const mouse = document.getElementById('mouse');
    if (isMouseEnabled) {
        mouse.style.display = 'flex';
    } else {
        mouse.style.display = 'none';
    }

    isMouseEnabled = !isMouseEnabled;
}

const calcXY = (ev) => {
    if (isTouch && ev.touches !== undefined) {
        return {
            x: ev.touches[0].clientX,
            y: ev.touches[0].clientY
        }
    }
    return {
        x: ev.clientX,
        y: ev.clientY
    }
}

const bindMouse = () => {

    document.querySelectorAll('[data-mouse="scroll-x-y"]')
        .forEach((el) => {
            let lastPositionX = 0;
            let lastPositionY = 0;

            el.addEventListener(pointerDownEvent, async (ev) => {
                const {x, y} = calcXY(ev);
                lastPositionX = x;
                lastPositionY = y;
            })

            el.addEventListener(pointerMoveEvent, async (ev) => {
                const {x, y} = calcXY(ev);
                const whichYDirection = (newPositionY) => {
                    return newPositionY - lastPositionY;
                }

                const whichXDirection = (newPositionX) => {
                    return newPositionX - lastPositionX;
                }

                let xDirection = whichXDirection(x);
                let yDirection = whichYDirection(y);

                if (Math.abs(xDirection) > 10) xDirection *= 2;
                if (Math.abs(yDirection) > 10) yDirection *= 2;

                lastPositionX = x;
                lastPositionY = y;

                if (xDirection != 0 && yDirection != 0) {
                    await mouseMove(Math.round(xDirection), Math.round(yDirection));
                }
            })
        });

    document.querySelectorAll('[data-mouse="scroll-y"]')
        .forEach((el) => {
            let lastPosition = 0;
            let scrollCounterUp = 0;
            let scrollCounterDown = 0;
            el.addEventListener(pointerMoveEvent, async (ev) => {
                const {y} = calcXY(ev);

                const whichDirection = (newPosition) => {
                    if (newPosition > lastPosition) {
                        return "down"
                    }
                    if (newPosition < lastPosition) {
                        return "up"
                    }
                    return "same";
                }

                const direction = whichDirection(y);
                lastPosition = y;

                if (direction === "up") {
                    scrollCounterDown = 0;
                    scrollCounterUp += 1;
                    if (scrollCounterUp > scrollSensitivity){
                        await mouseScrollUp(1);
                        scrollCounterUp = 0;
                    }
                }
                if (direction === "down") {
                    scrollCounterUp = 0;
                    scrollCounterDown += 1;
                    if (scrollCounterDown > scrollSensitivity){
                        await mouseScrollDown(1);
                        scrollCounterDown = 0;
                    }
                }

            });
        });

    document.querySelectorAll('[data-mouse="toggle"]')
        .forEach((el) => {
            el.addEventListener(pointerUpEvent, async (ev) => {
                toggleMouse();
                clearDiacriticsBuffer();
                clearWordBuffer();
                updateWordSuggestions();
            });
        });

    document.querySelectorAll('[data-mouse="left-click"]')
        .forEach((el) => {
            el.addEventListener(pointerDownEvent, async (ev) => {
                await mouseLeftPress();
                var element = ev.target;
                if (element.hasAttribute('data-feedback')) {
                    keyPressAllFeedback();
                }
            });
            el.addEventListener(pointerUpEvent, async (ev) => {
                await mouseLeftRelease();
            });
            el.addEventListener(pointerCancelEvent, async (ev) => {
                await mouseLeftRelease();
            });
        });

    document.querySelectorAll('[data-mouse="right-click"]')
        .forEach((el) => {
            el.addEventListener(pointerUpEvent, async (ev) => {
                await mouseRightClick();
                var element = ev.target;
                if (element.hasAttribute('data-feedback')) {
                    keyPressAllFeedback();
                }
            });
        });
}

document.addEventListener('DOMContentLoaded', async () => {
    await loadKeyPressAudio();
    bindMouse();
    bindKeys();
    toggleMouse()
});


